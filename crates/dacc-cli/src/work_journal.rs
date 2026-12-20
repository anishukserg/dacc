//! Запись событий в журнал под локом и коммит записи (решения 43, 48).

use crate::code;
use crate::config::Config;
use crate::lock::Lock;
use crate::work::{refused, usage, Refusal};
use crate::{commit, git, layout};
use dacc_journal::{fold, Event};
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::Duration;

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

/// Журнальный замок рабочей копии: ожидание — `DACC_JOURNAL_LOCK_WAIT` секунд, иначе
/// `default_wait`. Замок первый в порядке замков (журнал, затем коммит, выгрузка, сборка),
/// поэтому его берут все, кто пишет журнал или коммитит: запись события, `cargo dacc commit`,
/// перепорождение `work done` (работа w-journal-race). Замок не повторный: код под замком
/// входит в коммит внутренним входом `commit::run_tailed`, а не вторым захватом.
pub(crate) fn lock(repo: &git::Repo, default_wait: Duration) -> Result<Lock, String> {
    let wait = Lock::wait_from_env(JOURNAL_LOCK_WAIT_VAR, default_wait);
    Lock::acquire(&repo.git_dir.join(layout::JOURNAL_LOCK), wait)
        .map_err(|problem| format!("journal write is locked: {problem}"))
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
    let _lock = lock(repo, commit::DEFAULT_TIMEOUT)
        .map_err(|problem| refused(code::LOCK_NOT_ACQUIRED, problem))?;
    let (events, message) = crate::journal_tx::ensure_clean(repo).and_then(|()| decide())?;
    let file = repo.root.join(repo.config.journal_file());
    // Событие сверяется со свёрткой под локом: переход поверх нарушения или
    // гонки двух процессов отвергается до записи.
    let mut all = tree_events(&repo.root, &repo.config);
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
    text.push_str(&tables(&all[start..]));
    if let Err(error) = crate::journal_tx::write_atomic(&file, &text) {
        return Err(usage(
            code::EVENT_NOT_WRITTEN,
            format!("{} not written: {error}", file.display()),
        ));
    }
    let message_file = repo.git_dir.join(layout::JOURNAL_MESSAGE);
    if let Err(error) = fs::write(&message_file, &message) {
        rollback(repo, &file, &previous, existed, &text);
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
    // Отказ коммита откатывает дописанные события (событие без коммита — не история) до
    // вердикта коммита: строка о пропущенном откате не должна идти после него.
    let code = commit::run_tailed(&args, tail, &|| {
        rollback(repo, &file, &previous, existed, &text);
    });
    let _ = fs::remove_file(&message_file);
    Ok(code)
}

/// Откат записи журнала (работа w-journal-transaction): файл возвращается в
/// прежнее состояние — вплоть до отсутствия, — и его staged-копия
/// вычищается из индекса git, чтобы сбой не оставлял следа в репозитории.
/// Откат только своей записи (работа w-journal-race): `written` — текст, который записала эта
/// команда. Файл, изменённый после неё, и событие, уже вошедшее в HEAD чужим коммитом, не
/// трогаются — ни файл, ни индекс: откат стёр бы чужое или уже закоммиченное событие.
fn rollback(repo: &git::Repo, file: &Path, previous: &str, existed: bool, written: &str) {
    if let Some(why) = skip_reason(repo, file, written) {
        eprintln!("journal rollback skipped: {why}");
        return;
    }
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

/// Почему откат пропускается; `None` — откатывать можно.
fn skip_reason(repo: &git::Repo, file: &Path, written: &str) -> Option<&'static str> {
    if fs::read_to_string(file).ok().as_deref() != Some(written) {
        return Some("the journal file changed after this command wrote it; it is left as is");
    }
    let relative = file.strip_prefix(&repo.root).ok()?;
    let head = git::read(
        &repo.root,
        &["show", &format!("HEAD:{}", relative.to_string_lossy())],
    )?;
    // Файл уже равен `written`; HEAD с тем же текстом — запись этой команды вошла в HEAD целиком
    // (`git::read` обрезает конец строки, поэтому сравнение идёт без него).
    (head == written.trim_end())
        .then_some("the event of this command is already in HEAD (another commit took it); the file equals HEAD")
}

/// События журнала дерева в каталоге `root`: одна запись и прежний каталог вместе.
fn tree_events(root: &Path, config: &Config) -> Vec<Event> {
    let mut events = Vec::new();
    let file = root.join(config.journal_file());
    let dir = root.join(config.journal_dir());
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

/// Таблицы `[[events]]` событий для дописи в запись журнала.
fn tables(events: &[Event]) -> String {
    events.iter().map(Event::to_table).collect()
}

/// Накладывает события на запись журнала выгруженного дерева `tree`: полная калитка посадки
/// судит журнал таким, каким он станет после посадки (работа w-divergence-landing). Накладка
/// живёт только в каталоге калитки: рабочее дерево, индекс и журнал репозитория она не трогает.
pub(crate) fn overlay(tree: &Path, config: &Config, events: Vec<Event>) -> Result<(), String> {
    if events.is_empty() {
        return Ok(());
    }
    let mut all = tree_events(tree, config);
    let start = all.len();
    all.extend(dacc_journal::place_appended(&all, events));
    let file = tree.join(config.journal_file());
    let mut text = fs::read_to_string(&file).unwrap_or_default();
    text.push_str(&tables(&all[start..]));
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    }
    crate::journal_tx::write_atomic(&file, &text)
        .map_err(|error| format!("{} not written: {error}", file.display()))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    const BASE: &str =
        "[[events]]\nevent = \"started\"\nwork = \"w-base\"\nat = \"2026-10-09T09:00:00Z\"\n";
    const EVENT: &str = "[[events]]\nevent = \"abandoned\"\nwork = \"w-001\"\nat = \"2026-10-09T10:00:00Z\"\nreason = \"x\"\n";

    /// Репозиторий теста с журналом `BASE` в HEAD.
    fn repo(name: &str) -> git::Repo {
        let dir = std::env::temp_dir().join(format!("dacc-rollback-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("doc")).unwrap();
        for args in [
            &["init", "-q"][..],
            &["config", "user.name", "t"],
            &["config", "user.email", "t@t"],
            &["config", "commit.gpgsign", "false"],
        ] {
            git_in(&dir, args);
        }
        fs::write(dir.join("doc/journal.toml"), BASE).unwrap();
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "base"]);
        git::Repo::discover(&dir).unwrap()
    }

    fn git_in(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .current_dir(dir)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    }

    fn read(repo: &git::Repo) -> String {
        fs::read_to_string(repo.root.join("doc/journal.toml")).unwrap()
    }

    /// Накладка дописывает события к записи журнала дерева, не меняя прежнее, и без событий
    /// не создаёт файла: дерево без журнала остаётся деревом без журнала.
    #[test]
    fn overlay_appends_to_the_journal_of_the_tree_and_never_creates_an_empty_one() {
        let dir = std::env::temp_dir().join(format!("dacc-overlay-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let config = Config::default();
        let file = dir.join(config.journal_file());
        fs::create_dir_all(&dir).unwrap();
        overlay(&dir, &config, Vec::new()).unwrap();
        assert!(!file.exists());

        let event = Event::new(
            dacc_journal::Subject::Work("w-002".to_owned()),
            dacc_journal::time::now(),
            dacc_journal::Kind::Started { executor: None },
        );
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, BASE).unwrap();
        overlay(&dir, &config, vec![event]).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.starts_with(BASE), "{text}");
        assert!(text.contains("work = \"w-002\""), "{text}");
        assert_eq!(tree_events(&dir, &config).len(), 2, "{text}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Событие этой команды уже в HEAD (чужой коммит подобрал запись), коммит команды вернул
    /// nothing-to-commit: откат оставляет файл равным HEAD, а не возвращает его к `previous`.
    #[test]
    fn rollback_keeps_an_event_that_is_already_in_head() {
        let repo = repo("in-head");
        let written = format!("{BASE}{EVENT}");
        fs::write(repo.root.join("doc/journal.toml"), &written).unwrap();
        git_in(
            &repo.root,
            &["commit", "-q", "-am", "foreign commit took the event"],
        );

        let file = repo.root.join("doc/journal.toml");
        rollback(&repo, &file, BASE, true, &written);
        assert_eq!(read(&repo), written);
        let head = git::read(&repo.root, &["show", "HEAD:doc/journal.toml"]).unwrap();
        assert_eq!(head, written.trim_end());
        assert!(git::read(&repo.root, &["status", "--porcelain"])
            .unwrap()
            .is_empty());
    }

    /// Файл изменён после записи этой команды (чужая запись): откат его не трогает и не
    /// сбрасывает индекс журнала.
    #[test]
    fn rollback_leaves_a_file_changed_after_the_write() {
        let repo = repo("foreign");
        let written = format!("{BASE}{EVENT}");
        let foreign = format!("{written}[[events]]\nevent = \"started\"\nwork = \"w-002\"\nat = \"2026-10-09T11:00:00Z\"\n");
        fs::write(repo.root.join("doc/journal.toml"), &foreign).unwrap();
        git_in(&repo.root, &["add", "doc/journal.toml"]);

        let file = repo.root.join("doc/journal.toml");
        rollback(&repo, &file, BASE, true, &written);
        assert_eq!(read(&repo), foreign);
        let staged = git::read(&repo.root, &["diff", "--cached", "--name-only"]).unwrap();
        assert_eq!(staged, "doc/journal.toml");
    }

    /// Контроль: событие этой команды не в HEAD, файл равен записанному — откат работает как
    /// прежде: файл возвращается к `previous`, индекс вычищен.
    #[test]
    fn rollback_restores_the_previous_text_of_an_own_write() {
        let repo = repo("own");
        let written = format!("{BASE}{EVENT}");
        fs::write(repo.root.join("doc/journal.toml"), &written).unwrap();
        git_in(&repo.root, &["add", "doc/journal.toml"]);

        let file = repo.root.join("doc/journal.toml");
        rollback(&repo, &file, BASE, true, &written);
        assert_eq!(read(&repo), BASE);
        assert!(git::read(&repo.root, &["status", "--porcelain"])
            .unwrap()
            .is_empty());
    }

    /// Такой же блок события был в HEAD раньше, а запись этой команды новая: HEAD не равен
    /// записанному тексту, поэтому откат не пропускается (подстрока блока в HEAD не признак).
    #[test]
    fn rollback_is_not_skipped_for_a_block_equal_to_an_older_one_in_head() {
        let repo = repo("older-twin");
        let earlier = format!("{BASE}{EVENT}");
        fs::write(repo.root.join("doc/journal.toml"), &earlier).unwrap();
        git_in(&repo.root, &["commit", "-q", "-am", "the event, earlier"]);
        let written = format!("{earlier}{EVENT}");
        fs::write(repo.root.join("doc/journal.toml"), &written).unwrap();
        git_in(&repo.root, &["add", "doc/journal.toml"]);

        let file = repo.root.join("doc/journal.toml");
        rollback(&repo, &file, &earlier, true, &written);
        assert_eq!(read(&repo), earlier);
        assert!(git::read(&repo.root, &["status", "--porcelain"])
            .unwrap()
            .is_empty());
    }
}
