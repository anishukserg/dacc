//! Захват работы между рабочими копиями (работа w-journal-claims, ADR-57).
//!
//! Журнал и блокировка записи у каждой связанной копии свои, и без общего
//! знания две копии выдают себе одну работу. Захват — ссылка
//! `refs/dacc/claims/<работа>` в общем каталоге git, указывающая на blob
//! `worktree=<корень копии>` и `claimed_at=<время журнала>` (работа
//! w-flow-metrics: время захвата читают метрики потока). Создаётся она
//! `git update-ref` с пустым ожидаемым значением, поэтому из двух
//! одновременных захватов выигрывает один. Захват копии, которой больше нет в
//! `git worktree list`, свободен: его перехватывает `update-ref` с ожиданием
//! прежнего значения.
//!
//! Захват прежней версии — одна строка `worktree=…` — читается как прежде, его
//! время неизвестно. Обратное неверно: прежний инструмент прочтёт владельцем
//! обе строки нового захвата и сочтёт его брошенным, поэтому копии одного
//! репозитория обновляются вместе.

use crate::code;
use crate::git::{self, Repo};
use crate::work::{record_and_commit, refused, usage, Context, Record, Refusal};
use dacc_journal::{time, Event, Stage};
use std::io::Write;
use std::path::Path;
use std::process::Stdio;

/// Число попыток захвата при гонке за освободившуюся ссылку.
const ATTEMPTS: usize = 3;

/// Захват, прочитанный из общего хранилища ссылок.
pub(crate) struct Claim {
    pub work: String,
    /// Объект-значение ссылки: ожидаемое значение для снятия и перехвата.
    pub oid: String,
    /// Корень копии-владельца.
    pub worktree: String,
    /// Время захвата в формате журнала — то же, что у события `started`, ради
    /// которого захват взят. У захвата прежней версии времени нет.
    pub claimed_at: Option<String>,
}

/// Владелец и время захвата из значения ссылки. Владелец — первая строка
/// `worktree=…`, без неё значение не захват. Время — строка `claimed_at=…`
/// в формате журнала; нет строки или время негодно — `None`, захват остаётся
/// читаемым. Незнакомые строки пропускаются: захват более новой версии читается.
fn parse_holder(text: &str) -> Option<(String, Option<String>)> {
    let mut lines = text.lines();
    let worktree = lines.next()?.strip_prefix("worktree=")?.trim_end();
    let claimed_at = lines
        .find_map(|line| line.strip_prefix("claimed_at="))
        .map(str::trim_end)
        .filter(|at| time::is_timestamp(at))
        .map(str::to_owned);
    Some((worktree.to_owned(), claimed_at))
}

fn ref_name(work: &str) -> String {
    format!("refs/dacc/claims/{work}")
}

/// Все захваты репозитория; ссылка с нечитаемым значением пропускается.
pub(crate) fn all(repo: &Repo) -> Vec<Claim> {
    let listing = git::read(
        &repo.root,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/dacc/claims/",
        ],
    )
    .unwrap_or_default();
    listing
        .lines()
        .filter_map(|line| {
            let (name, oid) = line.split_once(' ')?;
            let work = name.strip_prefix("refs/dacc/claims/")?;
            let text = git::read(&repo.root, &["cat-file", "blob", oid])?;
            let (worktree, claimed_at) = parse_holder(&text)?;
            Some(Claim {
                work: work.to_owned(),
                oid: oid.to_owned(),
                worktree,
                claimed_at,
            })
        })
        .collect()
}

/// Корни живых рабочих копий: учтённых `git worktree list` и не помеченных
/// как устаревшие; каталог, исчезнувший с диска, копией не считается.
fn live_worktrees(repo: &Repo) -> Vec<String> {
    let listing = git::read(&repo.root, &["worktree", "list", "--porcelain"]).unwrap_or_default();
    let mut live = Vec::new();
    for block in listing.split("\n\n") {
        let path = block
            .lines()
            .find_map(|line| line.strip_prefix("worktree "));
        let prunable = block.lines().any(|line| line.starts_with("prunable"));
        if let Some(path) = path.filter(|path| !prunable && Path::new(path).exists()) {
            live.push(path.to_owned());
        }
    }
    live
}

fn mine(repo: &Repo) -> String {
    repo.root.to_string_lossy().into_owned()
}

/// Захваты, которые держат другие живые копии.
pub(crate) fn foreign(repo: &Repo) -> Vec<Claim> {
    let me = mine(repo);
    let live = live_worktrees(repo);
    all(repo)
        .into_iter()
        .filter(|claim| claim.worktree != me && live.contains(&claim.worktree))
        .collect()
}

/// Работа в полёте: занимает пропускную способность проверки
/// (`verification_capacity`).
pub(crate) struct Flight {
    pub work: String,
    /// Корень чужой копии, захватившей работу; `None` — работа начата в этой.
    pub worktree: Option<String>,
    /// Время захвата, если захват записан и несёт время.
    pub claimed_at: Option<String>,
}

/// Работы в полёте: начатые в журнале этой копии (по порядку плана), затем
/// захваченные чужими копиями работы, которых этот журнал ещё не видит. Одна
/// функция для `work next`, чей лимит она судит, и для `metrics`, чьи
/// числа обязаны с ним совпасть. `foreign` — [`foreign`] репозитория.
pub(crate) fn in_flight(
    context: &Context,
    works: &[(String, Record)],
    foreign: &[Claim],
) -> Vec<Flight> {
    let me = mine(&context.repo);
    let own = all(&context.repo);
    let mut flights: Vec<Flight> = works
        .iter()
        .filter(|(number, _)| context.journal.stage(number) == Stage::Started)
        .map(|(number, _)| Flight {
            work: number.clone(),
            worktree: None,
            claimed_at: own
                .iter()
                .find(|claim| claim.work == *number && claim.worktree == me)
                .and_then(|claim| claim.claimed_at.clone()),
        })
        .collect();
    for claim in foreign {
        let planned = context.journal.stage(&claim.work) == Stage::Planned;
        if planned && !flights.iter().any(|flight| flight.work == claim.work) {
            flights.push(Flight {
                work: claim.work.clone(),
                worktree: Some(claim.worktree.clone()),
                claimed_at: claim.claimed_at.clone(),
            });
        }
    }
    flights
}

fn refuse(claim: &Claim) -> Refusal {
    refused(
        code::WORK_CLAIMED,
        format!(
            "work {} is claimed by the worktree {}",
            claim.work, claim.worktree
        ),
    )
}

/// Отказ, если работу держит другая живая копия.
pub(crate) fn refuse_foreign(repo: &Repo, work: &str) -> Result<(), Refusal> {
    match foreign(repo).into_iter().find(|claim| claim.work == work) {
        Some(claim) => Err(refuse(&claim)),
        None => Ok(()),
    }
}

/// Записывает blob с владельцем и временем захвата и возвращает его объект.
fn write_holder(repo: &Repo, at: &str) -> Result<String, Refusal> {
    let failed = |problem: String| {
        usage(
            code::CLAIM_NOT_WRITTEN,
            format!("the claim cannot be written: {problem}"),
        )
    };
    let mut child = git::command(&repo.root)
        .args(["hash-object", "-w", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| failed(error.to_string()))?;
    let text = format!("worktree={}\nclaimed_at={at}\n", mine(repo));
    child
        .stdin
        .take()
        .ok_or_else(|| failed("no stdin".to_owned()))?
        .write_all(text.as_bytes())
        .map_err(|error| failed(error.to_string()))?;
    let out = child
        .wait_with_output()
        .map_err(|error| failed(error.to_string()))?;
    let oid = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success() && !oid.is_empty() {
        Ok(oid)
    } else {
        Err(failed("git hash-object failed".to_owned()))
    }
}

/// Захватывает работу для этой копии. Свободная работа создаётся атомарно;
/// захват устаревшей копии перехватывается с ожиданием его значения; свой
/// захват остаётся как есть. Возвращает объект захвата. `at` — время захвата;
/// `work next` передаёт то же значение, что пишет в событие `started`.
pub(crate) fn acquire(repo: &Repo, work: &str, at: &str) -> Result<String, Refusal> {
    let name = ref_name(work);
    let new = write_holder(repo, at)?;
    for _ in 0..ATTEMPTS {
        if git::succeeds(&repo.root, &["update-ref", &name, &new, ""]) {
            return Ok(new);
        }
        let Some(claim) = all(repo).into_iter().find(|claim| claim.work == work) else {
            continue;
        };
        if claim.worktree == mine(repo) {
            return Ok(claim.oid);
        }
        if live_worktrees(repo).contains(&claim.worktree) {
            return Err(refuse(&claim));
        }
        if git::succeeds(&repo.root, &["update-ref", &name, &new, &claim.oid]) {
            return Ok(new);
        }
    }
    Err(refused(
        code::CLAIM_CONTENDED,
        format!("work {work} is contended: its claim keeps changing"),
    ))
}

/// Снимает захват с ожиданием его значения: чужой или перехваченный захват не
/// затрагивается.
pub(crate) fn release_object(repo: &Repo, work: &str, oid: &str) {
    let _ = git::succeeds(&repo.root, &["update-ref", "-d", &ref_name(work), oid]);
}

/// Снимает собственный захват работы, если он есть.
pub(crate) fn release(repo: &Repo, work: &str) {
    let me = mine(repo);
    if let Some(claim) = all(repo)
        .into_iter()
        .find(|claim| claim.work == work && claim.worktree == me)
    {
        release_object(repo, work, &claim.oid);
    }
}

/// Работа завершена (приземлена или брошена): снимаются её захват и ссылка
/// снимка для проверки (`refs/dacc/reviewed/<работа>`), которая держала
/// проверенный коммит от сборки мусора до приземления.
pub(crate) fn finished(repo: &Repo, work: &str) {
    release(repo, work);
    crate::review_snapshot::release(repo, work);
}

/// Запись события работы с освобождением захвата: захват и снимок для
/// проверки снимаются, когда коммит события удался.
pub(crate) fn record(
    repo: &Repo,
    work: &str,
    events: Vec<Event>,
    message: &str,
) -> Result<u8, Refusal> {
    let code = record_and_commit(repo, events, message)?;
    if code == 0 {
        finished(repo, work);
    }
    Ok(code)
}

impl Context {
    /// Запись работы из плана для команды, решающей её судьбу (land, drop):
    /// работа, захваченная другой копией, не приземляется и не бросается.
    pub(crate) fn own_work(&self, id: &str) -> Result<Record, Refusal> {
        refuse_foreign(&self.repo, id)?;
        self.work(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Захват нового формата называет владельца и время; прежнего — только
    /// владельца; строки более новой версии пропускаются.
    #[test]
    fn a_holder_is_read_with_or_without_a_time() {
        let at = "2026-10-18T09:28:54Z";
        assert_eq!(
            parse_holder(&format!("worktree=/w/a\nclaimed_at={at}\n")),
            Some(("/w/a".to_owned(), Some(at.to_owned())))
        );
        assert_eq!(
            parse_holder("worktree=/w/a\n"),
            Some(("/w/a".to_owned(), None))
        );
        assert_eq!(
            parse_holder(&format!("worktree=/w/a\nfuture=1\nclaimed_at={at}\n")),
            Some(("/w/a".to_owned(), Some(at.to_owned())))
        );
        // Негодное время не отменяет захват: владелец прочитан, время неизвестно.
        assert_eq!(
            parse_holder("worktree=/w/a\nclaimed_at=yesterday\n"),
            Some(("/w/a".to_owned(), None))
        );
        // Без строки владельца первой значение не захват.
        assert_eq!(
            parse_holder(&format!("claimed_at={at}\nworktree=/w/a\n")),
            None
        );
        assert_eq!(parse_holder(""), None);
    }
}
