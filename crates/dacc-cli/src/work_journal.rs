//! Запись событий в журнал под локом и коммит записи (решения 43, 48).

use crate::code;
use crate::lock::Lock;
use crate::work::{refused, usage, Refusal};
use crate::{commit, git, layout};
use dacc_journal::{fold, Event};
use std::ffi::OsString;
use std::fs;
use std::path::Path;

/// Переменная, задающая ожидание журнального лока в секундах.
const JOURNAL_LOCK_WAIT_VAR: &str = "DACC_JOURNAL_LOCK_WAIT";

/// Дописывает события в одну запись журнала `journal.toml` и коммитит ровно её
/// (решение 43). Решение о событиях принимается под межпроцессным локом по
/// свежей свёртке: параллельный процесс получает отказ с кодом причины, а не
/// теряет событие в гонке за журнал (работы w-journal-lock и w-work-next).
/// Сверка версии инструмента с деревом перед записью (ADR-2026-048, работа
/// w-tool-version-check): расхождение — отказ мутирующей команды до события.
/// Read-only команды слоя доступа сверку не проходят и не отказывают.
pub(crate) fn ensure_no_drift(repo: &git::Repo) -> Result<(), Refusal> {
    match crate::version::drift(&repo.root) {
        Some(problem) => Err(refused(code::TOOL_VERSION_DRIFT, problem)),
        None => Ok(()),
    }
}

pub(crate) fn record_and_commit_under_lock(
    repo: &git::Repo,
    decide: impl FnOnce() -> Result<(Vec<Event>, String), Refusal>,
) -> Result<u8, Refusal> {
    record_and_commit_tailed(repo, decide, &String::new)
}

/// То же с хвостом ответа команды: `tail` печатается коммитом перед `next:` и
/// вердиктом (ADR-2026-064) — вердикт остаётся последней строкой.
pub(crate) fn record_and_commit_tailed(
    repo: &git::Repo,
    decide: impl FnOnce() -> Result<(Vec<Event>, String), Refusal>,
    tail: &dyn Fn() -> String,
) -> Result<u8, Refusal> {
    record_and_commit_with_paths(repo, decide, tail, &[], false)
}

/// То же вместе с путями содержания: коммит несёт их и запись журнала
/// (`work done`, ADR-2026-063 — приземление в одном коммите).
pub(crate) fn record_and_commit_with_paths(
    repo: &git::Repo,
    decide: impl FnOnce() -> Result<(Vec<Event>, String), Refusal>,
    tail: &dyn Fn() -> String,
    content: &[OsString],
    no_regen: bool,
) -> Result<u8, Refusal> {
    ensure_no_drift(repo)?;
    // Лок держится на весь commit::run с калиткой на минуты: ожидание не
    // короче ожидания коммита (работа w-lock-takeover).
    let wait = Lock::wait_from_env(JOURNAL_LOCK_WAIT_VAR, commit::DEFAULT_TIMEOUT);
    let _lock =
        Lock::acquire(&repo.git_dir.join(layout::JOURNAL_LOCK), wait).map_err(|problem| {
            refused(
                code::LOCK_NOT_ACQUIRED,
                format!("journal write is locked: {problem}"),
            )
        })?;
    let (events, message) = crate::journal_tx::ensure_clean(repo).and_then(|()| decide())?;
    let file = repo.root.join(repo.config.journal_file());
    // Событие сверяется со свёрткой под локом: переход поверх нарушения или
    // гонки двух процессов отвергается до записи.
    let mut all = journal_events(repo);
    let start = all.len();
    all.extend(dacc_journal::place_appended(&all, events));
    let (_, violations) = fold(&all, &[], &[]);
    if let Some(violation) = violations.into_iter().next() {
        return Err(refused(
            code::JOURNAL_NOT_FOLD,
            format!(
                "event does not fit the journal: {}: {}",
                violation.file, violation.reason
            ),
        ));
    }
    // Append-only: прежняя версия записи — префикс новой, поэтому читаем текущую
    // и дописываем события таблицами [[events]].
    let existed = file.exists();
    let previous = fs::read_to_string(&file).unwrap_or_default();
    let mut text = previous.clone();
    for event in &all[start..] {
        text.push_str(&event.to_table());
    }
    if let Err(error) = crate::journal_tx::write_atomic(&file, &text) {
        return Err(usage(
            code::EVENT_NOT_WRITTEN,
            format!("{} not written: {error}", file.display()),
        ));
    }
    let message_file = repo.git_dir.join(layout::JOURNAL_MESSAGE);
    if let Err(error) = fs::write(&message_file, &message) {
        rollback(repo, &file, &previous, existed);
        return Err(usage(
            code::COMMIT_MESSAGE_NOT_WRITTEN,
            format!("commit message not written: {error}"),
        ));
    }
    let relative = file.strip_prefix(&repo.root).unwrap_or(&file).to_owned();
    let mut args = vec![
        OsString::from("-F"),
        message_file.clone().into_os_string(),
        OsString::from("--"),
        relative.as_os_str().to_owned(),
    ];
    args.extend(
        content
            .iter()
            .filter(|path| **path != relative.as_os_str())
            .cloned(),
    );
    if no_regen {
        args.push(OsString::from(crate::regen::NO_REGEN));
    }
    let code = commit::run_tailed(&args, tail);
    let _ = fs::remove_file(&message_file);
    if code != 0 {
        // Откатить дописанные события: событие без коммита — не история.
        rollback(repo, &file, &previous, existed);
    }
    Ok(code)
}

/// Откат записи журнала (работа w-journal-transaction): файл возвращается в
/// прежнее состояние — вплоть до отсутствия, — и его staged-копия
/// вычищается из индекса git, чтобы сбой не оставлял следа в репозитории.
fn rollback(repo: &git::Repo, file: &Path, previous: &str, existed: bool) {
    if existed {
        let _ = crate::journal_tx::write_atomic(file, previous);
    } else {
        let _ = fs::remove_file(file);
    }
    if let Ok(relative) = file.strip_prefix(&repo.root) {
        git::succeeds(
            &repo.root,
            &["reset", "-q", "--", &relative.to_string_lossy()],
        );
    }
}

/// События журнала рабочего дерева: одна запись и прежний каталог вместе.
fn journal_events(repo: &git::Repo) -> Vec<Event> {
    let mut events = Vec::new();
    let file = repo.root.join(repo.config.journal_file());
    let dir = repo.root.join(repo.config.journal_dir());
    if let Ok((file_events, _)) = dacc_journal::read_file(&file) {
        events.extend(file_events);
    }
    if dir.is_dir() {
        if let Ok((dir_events, _)) = dacc_journal::read_dir(&dir) {
            events.extend(dir_events);
        }
    }
    events
}

/// Дописывает готовые события и коммитит их под локом записи журнала.
pub(crate) fn record_and_commit(
    repo: &git::Repo,
    events: Vec<Event>,
    message: &str,
) -> Result<u8, Refusal> {
    ensure_no_drift(repo)?;
    let message = message.to_owned();
    record_and_commit_under_lock(repo, move || Ok((events, message)))
}
