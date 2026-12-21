//! Приземление работы одним коммитом (ADR-2026-063):
//!
//! ```text
//! cargo dacc work done <w-slug> (-m <text>… | -F <file>) [--red-before <subject>]
//!     [--mutation-proof <subject>] [--anti-vacuum <subject>] [--trailer <trailer>]…
//!     [--no-regen] [--format json|text] [-- <paths>]
//! ```
//!
//! Команда заменяет пару `commit` и `work land`. Дерево будущего коммита —
//! HEAD с путями из рабочего дерева — собирается во временном индексе и
//! оформляется висячим коммитом (ссылки не двигаются, хуки не запускаются).
//! Дальше все проверки приземления идут по этому коммиту ровно теми же
//! функциями, что в `work land`: сообщение и основание, права профиля,
//! ослабление храповика относительно HEAD, RedBefore на родителе (HEAD),
//! полный ярус калитки на выгруженном дереве. Прошла калитка — под локом
//! журнала дописываются started (если его нет), gate и landed с
//! `commit = "self"` и `tree` — хэшем дерева без журнала, и создаётся один
//! git-коммит с содержанием и журналом. Доказательство полного яруса
//! записывается для этого хэша, поэтому хук pre-commit второй раз содержание не
//! проверяет, а сверяет только журнал. Захват работы и ссылка её снимка для
//! проверки снимаются.
//!
//! Без путей и без изменённых отслеживаемых файлов (чистое дерево) команда не
//! отказывает, если у работы есть содержимое в её коммитах (`work_range::has_content`):
//! коммит приземления несёт один журнал (и перепорождённое), его дерево — дерево HEAD.
//! Работа без содержимого — коммиты не меняют ничего, кроме журнала и записей плана, —
//! отказ `no-paths-listed`, как и у `commit`. Так работает ритуал долговечной привязки (ADR-2026-079): содержание
//! закоммичено, проверка называет этот коммит истории, запись проверки закоммичена,
//! `work done` приземляет без пустого коммита. Названные пути, которые ничего не
//! меняют, — прежний отказ `nothing-to-commit`; `commit` без путей отказывает как прежде.
//!
//! Порождённое порождается само (модуль `regen`): устаревшие AGENTS.md, снимок
//! рабочего пространства и проекции правил перепорождаются до сборки дерева и
//! входят в коммит; пол атак ниже числа прошедших поднимается и калитка
//! повторяется. `--no-regen` оставляет прежний отказ полного яруса.
//!
//! Любой отказ до коммита не оставляет следов: журнал не тронут, индекс чист,
//! коммита нет. Последняя строка — `COMMIT OK <sha>` или `WORK REFUSED: <reason>`.

mod candidate;

use crate::code;
use crate::commit::paths::{default_paths, nested_repository};
use crate::land_independence::{self, Author};
use crate::message_rules::{work_line, WORK_TRAILER};
use crate::work::{refused, usage, work_number, Refusal};
use crate::work_land::{
    ensure_landable, full_gate_run, landing_events, proof_flag, rehearsal, resolve_proofs,
    structured, Passed,
};
use crate::{git, land_rights, proof, regen};
use candidate::{candidate_for, candidate_tree};
use dacc_journal::{Proof, SELF_COMMIT};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

/// Разобранные аргументы команды.
struct Args {
    message: Message,
    proofs: Vec<Proof>,
    /// Пути после `--`; пусто — набор по умолчанию.
    paths: Vec<OsString>,
    /// `--no-regen`: порождённое не перепорождается.
    no_regen: bool,
}

/// Откуда берётся сообщение коммита.
enum Message {
    Inline(Vec<String>),
    File(PathBuf),
}

impl Args {
    fn parse(flags: &[&str]) -> Result<Args, Refusal> {
        let (mut inline, mut file, mut proofs) = (Vec::new(), None, Vec::new());
        let mut words = flags.iter();
        let mut paths = Vec::new();
        let mut no_regen = false;
        while let Some(&flag) = words.next() {
            if flag == "--" {
                paths = words.by_ref().map(OsString::from).collect();
                break;
            }
            if flag == regen::NO_REGEN {
                no_regen = true;
                continue;
            }
            let value = words
                .next()
                .copied()
                .ok_or_else(|| usage(code::FLAG_NEEDS_VALUE, format!("{flag} needs a value")))?;
            match flag {
                "-m" => inline.push(value.to_owned()),
                "-F" => file = Some(std::path::absolute(value).unwrap_or_else(|_| value.into())),
                "--red-before" | "--mutation-proof" | "--anti-vacuum" => {
                    proof_flag(&mut proofs, flag, value)?;
                }
                other => {
                    return Err(usage(
                        code::UNKNOWN_ARGUMENT,
                        format!("unknown argument {other}; paths are listed after --"),
                    ))
                }
            }
        }
        let message =
            match (file, inline.is_empty()) {
                (Some(_), false) => return Err(usage(
                    code::USAGE,
                    "-m and -F are alternatives: pass the message once, as a file or as -m parts",
                )),
                (Some(path), true) => Message::File(path),
                (None, false) => Message::Inline(inline),
                (None, true) => {
                    return Err(usage(
                        code::MESSAGE_FILE_REQUIRED,
                        "-F <readable message file> or -m <message> is required",
                    ))
                }
            };
        Ok(Args {
            message,
            proofs,
            paths,
            no_regen,
        })
    }

    fn text(&self) -> Result<String, Refusal> {
        match &self.message {
            Message::Inline(parts) => Ok(format!("{}\n", parts.join("\n\n"))),
            Message::File(path) => fs::read_to_string(path).map_err(|_| {
                usage(
                    code::MESSAGE_FILE_REQUIRED,
                    "-F <readable message file> or -m <message> is required",
                )
            }),
        }
    }
}

/// `cargo dacc work done`. Полный ярус отказал единственным «атак больше
/// точного пола» — пол поднимается в `dacc.toml`, файл входит в коммит, команда
/// повторяется; дальнейший отказ возвращает `dacc.toml` как был. Файлы,
/// перепорождённые первой попыткой, входят в пути повтора: к его началу они уже
/// свежи, и перепорождение их не вернёт.
pub(crate) fn done(id: &str, flags: &[&str], trailers: &[String]) -> Result<u8, Refusal> {
    let first = Args::parse(flags)?;
    let mut added = Vec::new();
    let mut pin_noted = false;
    let refusal = match attempt(id, flags, trailers, &mut added, &mut pin_noted) {
        Err(refusal) if refusal.code() == code::FULL_TIER_FAILED => refusal,
        other => return other,
    };
    if first.no_regen {
        return Err(refusal);
    }
    let Ok(repo) = git::Repo::discover(Path::new(".")) else {
        return Err(refusal);
    };
    let Some(raised) = regen::raise_floor(&repo, refusal.reason(), &first.paths) else {
        return Err(refusal);
    };
    regen::announce(&[regen::Raised::path()]);
    added.push(regen::Raised::path());
    let retried = attempt(id, flags, trailers, &mut added, &mut pin_noted);
    if retried.as_ref().map_or(true, |code| *code != 0) {
        raised.restore();
    }
    retried
}

/// Одна попытка приземления; `extra` — пути, добавленные командой сверх
/// названных. Попытка включает их в коммит и дописывает к ним перепорождённые
/// ею файлы, так что повтор получает пути всех предыдущих попыток.
fn attempt(
    id: &str,
    flags: &[&str],
    trailers: &[String],
    extra: &mut Vec<PathBuf>,
    pin_noted: &mut bool,
) -> Result<u8, Refusal> {
    let mut args = Args::parse(flags)?;
    let context = crate::work::Context::open_for_write()?;
    let repo = &context.repo;
    // Сверка версии — до перепорождения и калитки: дерево, с которым инструмент не работает,
    // получает отказ tool-version-drift, а не записанные файлы и отказ полного яруса.
    crate::work::ensure_no_drift(repo)?;
    let root = repo.root.as_path();
    let number = work_number(id)?;
    let work = context.own_work(id)?;
    let stage = ensure_landable(&context, id, &number, &work)?;
    let defect = work.defect.then_some(id);
    let regenerated = regenerate(repo, args.no_regen, pin_noted, defect)?;
    let text = with_trailers(&args.text()?, id, trailers)?;
    let mut paths = content_paths(&context, id, &args.paths)?;
    // Путей не названо, а изменённые отслеживаемые файлы — одни служебные: содержимое
    // работы тогда лежит в её коммитах, и оно проверяется ниже.
    let nothing_named = args.paths.is_empty()
        && !paths.iter().any(|path| {
            path.to_str()
                .is_none_or(|path| !crate::metrics::history::is_service(path, &repo.config))
        });
    regen::include(&mut paths, &regenerated);
    regen::include(&mut paths, extra);
    let fresh: Vec<PathBuf> = regenerated
        .into_iter()
        .filter(|path| !extra.contains(path))
        .collect();
    extra.extend(fresh);

    let (tree_id, commit) = candidate_for(repo, id, &paths, &text, nothing_named)?;

    // Права профиля и ослабление храповика — относительно HEAD, родителя.
    let landing = check_landing(repo, id, &commit)?;
    // Независимость проверки по радиусу (w-land-independence, ADR-2026-066).
    let author = Author::of(&context.journal, &number, stage);
    land_independence::check(repo, id, &commit, &landing.executor, &author)?;
    let journal = repo.config.journal_dir();
    let hash = proof::content_hash(root, &journal, &commit).ok_or_else(|| {
        usage(
            code::TREE_NOT_READ,
            "the tree of the future commit cannot be read",
        )
    })?;
    resolve_proofs(repo, id, &work, &commit, &mut args.proofs)?;
    let mut passed = Passed::pending(hash.clone(), SELF_COMMIT, args.proofs);
    let rehearsed = rehearsal(&work, &number, stage, &passed, &landing);
    let (verdict, prose) = full_gate_run(repo, &commit, rehearsed).map_err(|problem| {
        refused(
            code::FULL_TIER_FAILED,
            format!("the full gate tier did not pass on the tree of the future commit: {problem}"),
        )
    })?;
    // Доказательство для хэша: хук pre-commit не прогонит содержание снова.
    if let Err(error) = proof::record(&repo.common_dir, &hash, &prose, Some(&verdict.json())) {
        eprintln!("work done: proof not written: {error}");
    }

    passed.verdict = structured(&verdict);
    let events = landing_events(&number, stage, passed, &landing);
    // Срез последней работы: решение о closed принимается под локом по свежей
    // свёртке журнала, с учётом приземления этим коммитом.
    let slice_note = std::cell::RefCell::new(String::new());
    let mut events = events;
    let decide = || {
        // Под локом: файлы за время калитки не менялись, иначе событие
        // ссылалось бы на дерево, которого в коммите нет.
        match candidate_tree(repo, &paths) {
            Ok(now) if now == tree_id => {}
            _ => {
                return Err(refused(
                    code::TREE_CHANGED,
                    "the listed files changed between the gate and the commit",
                ))
            }
        }
        if let Some(note) = autoclose(&number, work.slice.as_deref(), &mut events) {
            *slice_note.borrow_mut() = note;
        }
        Ok((events, text))
    };
    let tail = || {
        format!(
            "work {id} is landed by this commit (commit = {SELF_COMMIT})\n{}",
            slice_note.borrow()
        )
    };
    let code = crate::work_journal::record_and_commit_with_paths(
        repo,
        decide,
        &tail,
        &paths,
        args.no_regen,
    )?;
    if code == 0 {
        crate::claims::finished(repo, id);
        crate::outcome::data(
            "landed",
            format!(
                "{{\"work\":{},\"commit\":{}}}",
                crate::format::string(id),
                crate::format::string(SELF_COMMIT)
            ),
        );
    }
    Ok(code)
}

/// Перепорождение порождённого перед сборкой дерева; возвращает изменённые файлы.
/// Строка о закреплении — один раз за команду, хотя попытка может повториться.
fn regenerate(
    repo: &git::Repo,
    no_regen: bool,
    pin_noted: &mut bool,
    defect: Option<&str>,
) -> Result<Vec<PathBuf>, Refusal> {
    let derived = if no_regen {
        regen::Derived::none()
    } else {
        // Под журнальным замком: параллельная запись события не попадёт в «тронутое» команды
        // перепорождения и в пути приземления. Замок отпускается до калитки — запись журнала
        // берёт его заново (работа w-journal-race).
        let _journal = crate::work_journal::lock(repo, crate::commit::DEFAULT_TIMEOUT)
            .map_err(|problem| refused(code::LOCK_NOT_ACQUIRED, problem))?;
        regen::regenerate_derived(repo, &repo.config)
    };
    let regenerated = derived.changed.clone();
    regen::announce(&regenerated);
    if let Some(id) = defect.filter(|_| derived.command_failed) {
        eprintln!("{}", regen_hint(id));
    }
    // Строка о закреплении — один раз за команду, хотя попытка может повториться.
    if !std::mem::replace(pin_noted, true) {
        derived.announce_pin();
    }
    Ok(regenerated)
}

/// Подсказка, когда `regen_command` не удалась у работы Divergence или Defect (работа
/// w-divergence-landing): пока запись ограничения `Resolved(w)`, а работа не приземлена, реестр
/// дерева не собирается, и команда проекта, которая его читает, падает. Файлы, которые она
/// порождает (записи `upgrade!`, решения), приземление «одним заходом» не обновит.
fn regen_hint(id: &str) -> String {
    format!(
        "work done: if the registry does not build because a limitation record names {id} as Resolved before it lands, content that regen_command generates from (upgrade records, decisions) cannot go in the same landing: commit that content first with the limitation still Live, then run cargo dacc work done {id} -- <the limitation record>"
    )
}

/// Права профиля и ослабление храповика — относительно HEAD, родителя.
fn check_landing(
    repo: &git::Repo,
    id: &str,
    commit: &str,
) -> Result<land_rights::Landing, Refusal> {
    land_rights::check(repo, id, commit).map_err(|refusal| {
        // Подпись нужна коммиту, который ослабляет: коммиту приземления, которого ещё нет,
        // подписи не поставить; ослабляющий коммит работы до него — можно.
        if refusal.code() == code::LOOSEN_UNSIGNED
            && refusal.reason().contains(proof::short(commit))
        {
            refused(
                code::LOOSEN_SIGN_DONE,
                format!(
                    "{}; work done cannot satisfy loosen_requires_signature",
                    refusal.reason()
                ),
            )
        } else {
            refusal
        }
    })
}

/// Дописывает closed среза, если приземляемая работа последняя и контракт
/// среза исполняется; возвращает строку ответа о срезе (пусто — говорить не о
/// чем).
fn autoclose(
    number: &str,
    slice: Option<&str>,
    events: &mut Vec<dacc_journal::Event>,
) -> Option<String> {
    let context = crate::work::Context::open().ok()?;
    match crate::work_close::on_landing(&context, number, slice) {
        crate::work_close::Autoclose::NotLast => None,
        crate::work_close::Autoclose::Close(event) => {
            let slice = slice.unwrap_or_default();
            events.push(*event);
            Some(format!("slice {slice} is closed by this commit\n"))
        }
        crate::work_close::Autoclose::Stays(reason) => {
            let slice = slice.unwrap_or_default();
            Some(format!("slice {slice} stays open: {reason}\n"))
        }
    }
}

/// Пути содержания: названные или набор по умолчанию, и запись работы, если
/// она новая или изменена.
fn content_paths(
    context: &crate::work::Context,
    id: &str,
    explicit: &[OsString],
) -> Result<Vec<OsString>, Refusal> {
    let root = context.repo.root.as_path();
    let mut paths: Vec<OsString> = if explicit.is_empty() {
        default_paths(root)
    } else {
        explicit.to_vec()
    };
    let record = format!("{}/{id}.rs", context.repo.config.work_dir());
    let changed =
        git::read(root, &["status", "--porcelain", "--", &record]).is_some_and(|s| !s.is_empty());
    if changed
        && !paths
            .iter()
            .any(|path| path.to_str() == Some(record.as_str()))
    {
        paths.push(OsString::from(record));
    }
    // Пустой набор законен: коммит приземления несёт один журнал (содержание уже
    // закоммичено, проверка называет его коммит). `commit` без путей по-прежнему отказывает.
    if let Some(nested) = nested_repository(root, &paths) {
        return Err(usage(
            code::NESTED_REPOSITORY,
            format!("{nested} is (or lies in) a nested git repository: git would record it as a gitlink"),
        ));
    }
    Ok(paths)
}

/// Сообщение с трейлером основания и добавленными трейлерами. Трейлер другой
/// работы — отказ: коммит приземляет одну работу.
fn with_trailers(text: &str, id: &str, extra: &[String]) -> Result<String, Refusal> {
    let basis = work_line(id);
    if let Some(other) = text
        .lines()
        .find(|line| line.starts_with(WORK_TRAILER) && *line != basis)
    {
        return Err(usage(
            code::USAGE,
            format!("the message says `{other}`, but the command lands {id}"),
        ));
    }
    let body = text.trim_end();
    let present: Vec<&str> = body.lines().collect();
    let mut wanted: Vec<&str> = Vec::new();
    if !present.contains(&basis.as_str()) {
        wanted.push(&basis);
    }
    wanted.extend(
        extra
            .iter()
            .map(String::as_str)
            .filter(|trailer| !present.contains(trailer)),
    );
    if wanted.is_empty() {
        return Ok(format!("{body}\n"));
    }
    // Трейлеры продолжают последний абзац, если он сам из трейлеров.
    let continues = body
        .rsplit_once("\n\n")
        .is_some_and(|(_, tail)| tail.lines().all(trailer_like));
    let separator = if continues { "\n" } else { "\n\n" };
    Ok(format!("{body}{separator}{}\n", wanted.join("\n")))
}

/// Строка вида `Ключ: значение` без пробелов в ключе.
fn trailer_like(line: &str) -> bool {
    line.split_once(": ")
        .is_some_and(|(key, _)| !key.is_empty() && !key.contains(' '))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Подсказка называет работу и оба шага: содержание с Live, затем посадка с записью.
    #[test]
    fn the_regen_hint_names_the_work_and_the_two_steps() {
        let hint = regen_hint("w-x");
        assert_eq!(hint.matches("w-x").count(), 2, "{hint}");
        assert!(
            hint.contains("first with the limitation still Live"),
            "{hint}"
        );
        assert!(hint.ends_with("-- <the limitation record>"), "{hint}");
    }

    #[test]
    fn trailers_join_the_last_trailer_block_or_start_one() {
        let plain = with_trailers("[FEAT](cli): тема\n\nтело\n", "w-1", &[]).unwrap();
        assert_eq!(plain, "[FEAT](cli): тема\n\nтело\n\nDacc-Work: w-1\n");
        let block =
            with_trailers("[FEAT](cli): тема\n\nDacc-Loosen: причина\n", "w-1", &[]).unwrap();
        assert_eq!(
            block,
            "[FEAT](cli): тема\n\nDacc-Loosen: причина\nDacc-Work: w-1\n"
        );
        let present = with_trailers("[FEAT](cli): тема\n\nDacc-Work: w-1\n", "w-1", &[]).unwrap();
        assert_eq!(present, "[FEAT](cli): тема\n\nDacc-Work: w-1\n");
        let extra = with_trailers(
            "[FEAT](cli): тема\n",
            "w-1",
            &["Dacc-Loosen: ок".to_owned()],
        )
        .unwrap();
        assert_eq!(
            extra,
            "[FEAT](cli): тема\n\nDacc-Work: w-1\nDacc-Loosen: ок\n"
        );
    }

    #[test]
    fn another_work_trailer_is_refused() {
        let error = with_trailers("[FEAT](cli): тема\n\nDacc-Work: w-2\n", "w-1", &[]).unwrap_err();
        assert!(error.reason().contains("w-2"), "{}", error.reason());
    }

    #[test]
    fn arguments_take_message_proofs_and_paths() {
        let args = Args::parse(&["-m", "тема", "--red-before", "t", "--", "a", "b"]).unwrap();
        assert!(matches!(args.message, Message::Inline(ref parts) if parts == &["тема"]));
        assert_eq!(args.proofs.len(), 1);
        assert_eq!(args.paths, [OsString::from("a"), OsString::from("b")]);
        for bad in [
            &["--", "a"][..],
            &["-m", "т", "-F", "f"],
            &["-m", "т", "x"],
            &["-m"],
        ] {
            assert!(Args::parse(bad).is_err(), "{bad:?}");
        }
    }
}
