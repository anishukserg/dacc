//! Выбор яруса коммита хуком pre-commit (ADR-2026-077, работа
//! w-gate-records-tier).
//!
//! Коммит, все пути которого — записи реестра и порождённое из них, проходит
//! ярус записей (`gate::records`), а не ярус коммита. Список путей разрешающий:
//! путь, не названный явно, ведёт на обычный ярус, и сомнение любого вида — тоже.
//!
//! Названы: каталоги реестра `adr`, `rfc`, `thrust`, `slice`, `work`, `review`,
//! `limitation`, `obligation`, `upgrade`, `intake`, `invariant` — от каталога
//! реестра из `dacc.toml` (`doc`), а не от слова `doc`; журнал — `journal.toml` и
//! каталог `journal`; порождённое — `CHANGELOG.md`, `AGENTS.md` и пути
//! `derived_paths` настройки. На обычный ярус ведут `rule`, `component`,
//! `admission`, `level`, `guarantee` (они влияют на код и на права), таксономия,
//! `build.rs`, `lib.rs`, манифесты, снимок рабочего пространства, проекции правил,
//! `dacc.toml` и всё остальное. `derived_paths` расширяет список: проект называет
//! там порождённое, не код.
//!
//! Пути берутся из разности HEAD с деревом индекса, `git diff-tree` без
//! распознавания переименований: переименование — удаление старого пути и
//! добавление нового, и судятся обе стороны. Обычный ярус выбирают также: первый
//! коммит (нет HEAD), идущее слияние (`MERGE_HEAD`), пути, которые определить не
//! удалось, проект с `gate_command` (калитка проекта делает то, чего DACC не
//! знает), приземление в журнале и просьба `--commit-tier`. Приземление
//! находится разбором журнала — новое событие `landed` среди событий дерева
//! индекса, — а не по пути.
//!
//! Просьба `cargo dacc commit --commit-tier` доходит до хука переменной
//! окружения `DACC_COMMIT_TIER`: git отдаёт окружение хуку. Тем же способом ярус
//! выключает и настоящий `git commit`.

use crate::config::Config;
use crate::git;
use dacc_journal::{format, Event, Kind};
use std::path::Path;
use std::process::Stdio;

/// Переменная окружения, которой просят обычный ярус коммита; пустое значение
/// и `0` не просят.
pub(crate) const COMMIT_TIER_ENV: &str = "DACC_COMMIT_TIER";

/// Каталоги записей реестра, чьи пути ведут на ярус записей.
const RECORD_DIRS: [&str; 11] = [
    "adr",
    "rfc",
    "thrust",
    "slice",
    "work",
    "review",
    "limitation",
    "obligation",
    "upgrade",
    "intake",
    "invariant",
];

/// Порождённые файлы в корне репозитория.
const GENERATED: [&str; 2] = ["CHANGELOG.md", "AGENTS.md"];

/// Ярус, который выбрал хук.
pub(super) enum Tier {
    /// Ярус записей; число путей коммита.
    Records(usize),
    /// Обычный ярус коммита; причина.
    Commit(String),
}

impl Tier {
    pub(super) fn is_records(&self) -> bool {
        matches!(self, Tier::Records(_))
    }

    /// Строка хука о выборе: до первого шага калитки.
    pub(super) fn line(&self) -> String {
        match self {
            Tier::Records(paths) => format!(
                "pre-commit: records tier — {paths} path(s), every one a registry record or generated from the records"
            ),
            Tier::Commit(why) => format!("pre-commit: commit tier — {why}"),
        }
    }
}

/// Ярус коммита, который создаётся: `tree` — дерево его индекса. Нет дерева —
/// сомнение.
pub(super) fn choose(repo: &git::Repo, tree: Option<&str>) -> Tier {
    match records_paths(repo, tree) {
        Ok(paths) => Tier::Records(paths),
        Err(why) => Tier::Commit(why),
    }
}

/// Калитка вернула вердикт яруса записей. Хук просил этот ярус; нет
/// структурного вердикта — ярус считается записей: доказательство в файле
/// яруса безопаснее обычного, потому что его принимает только этот ярус.
pub(super) fn ran_records(structured: Option<&str>) -> bool {
    structured.is_none_or(|json| json.contains("\"tier\":\"records\""))
}

fn forced() -> bool {
    std::env::var_os(COMMIT_TIER_ENV).is_some_and(|value| !value.is_empty() && value != "0")
}

/// Число путей коммита, если он весь — ярус записей; иначе причина обычного яруса.
fn records_paths(repo: &git::Repo, tree: Option<&str>) -> Result<usize, String> {
    if forced() {
        return Err(format!("{COMMIT_TIER_ENV} is set (--commit-tier)"));
    }
    let root = repo.root.as_path();
    let tree = tree.ok_or("the tree of the commit is not known")?;
    if repo.git_dir.join("MERGE_HEAD").exists() {
        return Err("a merge is in progress".to_owned());
    }
    if !git::succeeds(root, &["rev-parse", "--verify", "-q", "HEAD^{commit}"]) {
        return Err("no HEAD: the first commit".to_owned());
    }
    let config = Config::read_tree(root, tree)
        .map_err(|_| "dacc.toml of the commit tree cannot be read".to_owned())?;
    if config.gate_command.is_some() {
        return Err("gate_command is set: the project's own gate runs".to_owned());
    }
    let paths = changed_paths(root, tree).ok_or("the changed paths are not known")?;
    if paths.is_empty() {
        return Err("the commit changes no path".to_owned());
    }
    if let Some(path) = outside(&paths, &config) {
        return Err(format!("{path} is not a registry record"));
    }
    if paths.iter().any(|path| is_journal(path, &config)) && adds_landing(root, &config, tree)? {
        return Err("the journal adds a landing".to_owned());
    }
    Ok(paths.len())
}

/// Пути, изменённые деревом индекса против HEAD; обе стороны переименования.
/// `None` — git не ответил.
fn changed_paths(root: &Path, tree: &str) -> Option<Vec<String>> {
    let out = git::command(root)
        .args([
            "diff-tree",
            "-r",
            "-z",
            "--no-renames",
            "--name-only",
            "HEAD",
            tree,
        ])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    Some(
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Первый путь вне списка яруса записей.
fn outside<'a>(paths: &'a [String], config: &Config) -> Option<&'a String> {
    paths.iter().find(|path| !is_record(path, config))
}

/// Путь `path` — файл `dir` либо сам `dir`.
fn under(path: &str, dir: &str) -> bool {
    path == dir
        || path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn is_journal(path: &str, config: &Config) -> bool {
    path == config.journal_file()
        || path
            .strip_prefix(&config.journal_dir())
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Путь ведёт на ярус записей: запись реестра, журнал или порождённое.
fn is_record(path: &str, config: &Config) -> bool {
    if GENERATED.contains(&path) || is_journal(path, config) {
        return true;
    }
    if config.derived_paths.iter().any(|dir| under(path, dir)) {
        return true;
    }
    RECORD_DIRS.iter().any(|kind| {
        path.strip_prefix(&format!("{}/{kind}/", config.doc))
            .is_some_and(|file| !file.is_empty())
    })
}

/// Дописывает ли дерево индекса в журнал событие `landed`, которого нет в HEAD.
/// Журнал, который не читается, — сомнение: `Err` с причиной.
fn adds_landing(root: &Path, config: &Config, tree: &str) -> Result<bool, String> {
    let old = events_at(root, config, "HEAD")?;
    let new = events_at(root, config, tree)?;
    Ok(new.iter().any(|event| {
        matches!(event.kind, Kind::Landed { .. })
            && !old.iter().any(|known| {
                known.subject == event.subject
                    && known.at == event.at
                    && known.kind == event.kind
                    && known.bootstrap == event.bootstrap
            })
    }))
}

/// События журнала ревизии: запись `journal.toml` и файлы прежнего каталога.
/// Нет файла — нет событий; негодное событие — отказ.
fn events_at(root: &Path, config: &Config, rev: &str) -> Result<Vec<Event>, String> {
    let unreadable = |file: &str| format!("the journal ({file}) cannot be read");
    let mut events = Vec::new();
    let file = config.journal_file();
    if let Some(text) = git::read(root, &["show", &format!("{rev}:{file}")]) {
        let records = format::parse_events(&text).map_err(|_| unreadable(&file))?;
        for (index, record) in records.iter().enumerate() {
            events.push(Event::from_entry(record, index).map_err(|_| unreadable(&file))?);
        }
    }
    let dir = config.journal_dir();
    let listing = git::read(
        root,
        &["ls-tree", "-r", "-z", "--name-only", rev, "--", &dir],
    );
    for path in listing.as_deref().unwrap_or_default().split('\0') {
        let Some(relative) = path.strip_prefix(&format!("{dir}/")) else {
            continue;
        };
        if Path::new(relative)
            .extension()
            .is_none_or(|ext| ext != "toml")
        {
            continue;
        }
        let text =
            git::read(root, &["show", &format!("{rev}:{path}")]).ok_or_else(|| unreadable(path))?;
        events.push(dacc_journal::parse_event(relative, &text).map_err(|_| unreadable(path))?);
    }
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(text: &str) -> Config {
        let dir =
            std::env::temp_dir().join(format!("dacc-tier-{}-{}", std::process::id(), text.len()));
        std::fs::create_dir_all(&dir).expect("каталог");
        std::fs::write(dir.join("dacc.toml"), text).expect("настройка");
        let config = Config::read_dir(&dir).expect("настройка читается");
        let _ = std::fs::remove_dir_all(&dir);
        config
    }

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|path| (*path).to_owned()).collect()
    }

    #[test]
    fn the_list_names_records_the_journal_and_the_generated_files() {
        let config = config("derived_paths = \"site/src schema.json\"\n");
        for path in [
            "doc/adr/a.rs",
            "doc/work/w.rs",
            "doc/invariant/i.rs",
            "doc/journal.toml",
            "doc/journal/w/started.toml",
            "CHANGELOG.md",
            "AGENTS.md",
            "site/src/x/y.md",
            "schema.json",
        ] {
            assert!(is_record(path, &config), "{path}");
        }
    }

    #[test]
    fn anything_else_is_outside_the_list() {
        let config = config("derived_paths = \"site/src\"\n");
        for path in [
            "doc/rule/r.rs",
            "doc/component/c.rs",
            "doc/admission/a.rs",
            "doc/level/l.rs",
            "doc/guarantee/g.rs",
            "doc/taxonomy.rs",
            "doc/lib.rs",
            "doc/build.rs",
            "doc/Cargo.toml",
            "doc/workspace.tsv",
            "doc/adr",
            "doc/adr/",
            "doc/adr.rs",
            "doc/journal.toml.bak",
            "doc/journals/x.toml",
            "Cargo.toml",
            "Cargo.lock",
            "dacc.toml",
            "dacc.rules",
            "src/lib.rs",
            "site/srcs/x.md",
            "docs/adr/a.rs",
            "AGENTS.md.bak",
            "sub/AGENTS.md",
        ] {
            assert!(!is_record(path, &config), "{path}");
        }
    }

    #[test]
    fn the_registry_directory_is_the_configured_one() {
        let config = config("doc = \"docs/registry\"\n");
        assert!(is_record("docs/registry/work/w.rs", &config));
        assert!(is_record("docs/registry/journal.toml", &config));
        assert!(!is_record("doc/work/w.rs", &config));
        assert!(!is_record("docs/registry/rule/r.rs", &config));
    }

    #[test]
    fn one_path_outside_makes_the_whole_commit_outside() {
        let config = config("");
        let mixed = paths(&["doc/work/w.rs", "src/lib.rs", "doc/adr/a.rs"]);
        assert_eq!(
            outside(&mixed, &config).map(String::as_str),
            Some("src/lib.rs")
        );
        assert_eq!(outside(&paths(&["doc/work/w.rs"]), &config), None);
    }

    #[test]
    fn a_proof_is_a_records_proof_unless_the_verdict_says_it_was_not_the_records_tier() {
        assert!(ran_records(Some("{\"ok\":true,\"tier\":\"records\"}")));
        assert!(!ran_records(Some(
            "{\"ok\":true,\"passed\":16,\"total\":16}"
        )));
        assert!(ran_records(None));
    }
}
