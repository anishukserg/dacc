//! Ремонт свёртки отменой событий (работа w-journal-void, ADR-2026-057,
//! «Компенсация»):
//!
//! ```text
//! cargo dacc journal void <journal.toml#N>… --reason <text> [--work <w-slug>]
//! ```
//!
//! Две ветки, слитые в одну, дают журналу повтор — например, два `started`
//! одной работы, — и свёртка нарушена. Журнал только дописывается, поэтому
//! команда не стирает повтор, а дописывает по событию `void` на каждую названную
//! позицию. Команда — только ремонт: она отказывает, если свёртка уже чиста
//! (`void-not-a-repair`) или остаётся нарушенной и после отмены
//! (`void-does-not-repair`), и каждая названная позиция нужна ремонту
//! (`void-not-necessary`). Отмена убирает событие из свёртки, поэтому она
//! требует право приземления профиля исполнителя, а не просто авторство.
//!
//! Событие `void` несёт предмет отменяемого события: проверки реестра, которые
//! читают предметы журнала, видят знакомую работу или срез, а человек в истории
//! видит, чьё событие отменено. Основание коммита — работа этого предмета;
//! для среза основание названо флагом `--work`.

use crate::code;
use crate::config;
use crate::git;
use crate::work::{
    finish, message, record_and_commit_under_lock, refused, usage, words, work_number, Record,
    Refusal,
};
use dacc_journal::{fold, place_appended, time, Event, Kind, Subject, Violation};
use std::ffi::OsString;
use std::fs;
use std::path::Path;

const VOID_USAGE: &str = "journal void <journal.toml#N>… --reason <text> [--work <w-slug>]";

/// Префикс позиции записи журнала.
const ENTRY_PREFIX: &str = "journal.toml#";

/// `cargo dacc journal void …`.
pub fn run(args: &[OsString]) -> u8 {
    finish(words(args).and_then(|(words, trailers)| {
        let mut positions: Vec<String> = Vec::new();
        let mut reason: Option<String> = None;
        let mut basis: Option<String> = None;
        let mut rest = words.into_iter();
        while let Some(word) = rest.next() {
            match word.as_str() {
                "--reason" => {
                    reason = Some(rest.next().unwrap_or_default());
                }
                "--work" => {
                    basis = Some(
                        rest.next()
                            .ok_or_else(|| usage(code::USAGE, "--work needs a work id"))?,
                    );
                }
                flag if flag.starts_with("--") => return Err(usage(code::USAGE, VOID_USAGE)),
                _ => {
                    if !is_position(&word) {
                        return Err(usage(
                            code::VOID_POSITION,
                            format!("{word} is not a position of the form journal.toml#3"),
                        ));
                    }
                    if !positions.contains(&word) {
                        positions.push(word);
                    }
                }
            }
        }
        let reason = reason
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
            .ok_or_else(|| usage(code::REASON_REQUIRED, "journal void needs --reason <text>"))?;
        if positions.is_empty() {
            return Err(usage(code::USAGE, VOID_USAGE));
        }
        void(&positions, &reason, basis.as_deref(), &trailers)
    }))
}

/// `journal.toml#<N>` с номером записи — числом.
fn is_position(text: &str) -> bool {
    text.strip_prefix(ENTRY_PREFIX)
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
}

fn void(
    positions: &[String],
    reason: &str,
    basis: Option<&str>,
    trailers: &[String],
) -> Result<u8, Refusal> {
    let repo = git::Repo::discover(Path::new("."))
        .map_err(|problem| usage(code::REPO_DISCOVER, problem))?;
    // Отмена скрывает событие от свёртки — право приземления, а не авторства.
    let records = crate::access::admission::rights_in_force(&repo, "HEAD")?;
    let landing =
        crate::access::admission::right(&repo.root.join(&repo.config.doc), records, "landing");
    if !landing.allowed {
        let profile = if landing.profile.is_empty() {
            "none".to_owned()
        } else {
            landing.profile
        };
        return Err(refused(
            code::LANDING_DENIED,
            format!(
                "journal void is not allowed without the landing right: profile {profile}: {}",
                landing.reason
            ),
        ));
    }
    record_and_commit_under_lock(&repo, || {
        let (events, unread) = load(&repo);
        let (_, broken) = fold(&events, &[], &[]);
        if unread.is_empty() && broken.is_empty() {
            return Err(refused(
                code::VOID_NOT_A_REPAIR,
                "the journal folds without violations: void only repairs a broken fold",
            ));
        }
        let mut voids = Vec::new();
        for position in positions {
            let target = events
                .iter()
                .find(|event| event.file == *position)
                .ok_or_else(|| {
                    refused(
                        code::VOID_UNKNOWN_POSITION,
                        format!("the journal has no event at {position}"),
                    )
                })?;
            voids.push(Event::new(
                target.subject.clone(),
                time::now(),
                Kind::Void {
                    voids: position.clone(),
                    reason: reason.to_owned(),
                },
            ));
        }
        let basis = basis_work(basis, &voids)?;
        let area = area_of(&repo, &basis)?;

        // «Только ремонт»: без названных событий свёртка обязана пройти.
        let mut all = events.clone();
        all.extend(place_appended(&events, voids.clone()));
        let (_, remaining) = fold(&all, &[], &[]);
        if let Some(violation) = unread.iter().chain(&remaining).next() {
            return Err(refused(
                code::VOID_DOES_NOT_REPAIR,
                format!(
                    "the journal stays broken without {}: {}: {}",
                    positions.join(", "),
                    violation.file,
                    violation.reason
                ),
            ));
        }

        // Минимальность: каждая названная позиция нужна ремонту. Без неё при
        // остальных отменах свёртка осталась бы нарушенной; иначе отмена
        // скрывает здоровое событие.
        let unnecessary: Vec<&str> = (0..voids.len())
            .filter(|skipped| {
                let mut subset = events.clone();
                let others = voids
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| index != skipped)
                    .map(|(_, event)| event.clone())
                    .collect();
                subset.extend(place_appended(&events, others));
                fold(&subset, &[], &[]).1.is_empty()
            })
            .map(|skipped| positions[skipped].as_str())
            .collect();
        if !unnecessary.is_empty() {
            return Err(refused(
                code::VOID_NOT_NECESSARY,
                format!(
                    "the fold is repaired without {}: void only the events that break it",
                    unnecessary.join(", ")
                ),
            ));
        }

        let body = format!("Voided: {}.\nReason: {reason}.", positions.join(", "));
        let message = message(
            &config::fill(&repo.config.subject_voided, &area, &basis),
            &body,
            &format!("Dacc-Work: {basis}"),
            trailers,
        );
        Ok((voids, message))
    })
}

/// События журнала рабочего дерева и нарушения чтения: свёртка — судья, но
/// нечитаемая запись не событие, и отмена её не чинит.
fn load(repo: &git::Repo) -> (Vec<Event>, Vec<Violation>) {
    let mut events = Vec::new();
    let mut unread = Vec::new();
    let file = repo.root.join(repo.config.journal_file());
    let dir = repo.root.join(repo.config.journal_dir());
    if let Ok((read, violations)) = dacc_journal::read_file(&file) {
        events.extend(read);
        unread.extend(violations);
    }
    if dir.is_dir() {
        if let Ok((read, violations)) = dacc_journal::read_dir(&dir) {
            events.extend(read);
            unread.extend(violations);
        }
    }
    (events, unread)
}

/// Работа-основание коммита: названная флагом или работа предмета первой
/// отмены. У среза основания нет, и его называет человек.
fn basis_work(named: Option<&str>, voids: &[Event]) -> Result<String, Refusal> {
    if let Some(id) = named {
        return work_number(id);
    }
    match voids.first().map(|event| &event.subject) {
        Some(Subject::Work(number)) => Ok(number.clone()),
        _ => Err(usage(
            code::USAGE,
            "the voided event is not a work event: name the basis with --work <w-slug>",
        )),
    }
}

/// Область темы коммита — подсистема работы-основания из плана.
fn area_of(repo: &git::Repo, work: &str) -> Result<String, Refusal> {
    let dir = repo.config.work_dir();
    let path = repo.root.join(&dir).join(format!("{work}.rs"));
    let text = fs::read_to_string(&path).map_err(|_| {
        refused(
            code::WORK_NOT_IN_PLAN,
            format!("{work} is not in the plan: no file {dir}/{work}.rs"),
        )
    })?;
    Record::parse(&text).area(work).map(str::to_owned)
}
