//! Динамика известного долга: сколько записей `known` держат все `rule!`
//! реестра в последних коммитах, менявших записи правил.
//!
//! Это точная, а не упрощённая динамика: число в каждой точке считает та же
//! [`known_debt`], что судит калитка и показывает `status`, — по дереву
//! коммита, а не по тексту записей. Точки — только коммиты, менявшие каталог
//! `<doc>/rule`: долг лежит в записях правил, между такими коммитами он не
//! меняется, а сотни остальных коммитов были бы повторами одной точки.
//! Каталог реестра коммита выгружается во временное дерево через временный
//! индекс — индекс и рабочее дерево репозитория не затрагиваются.
//!
//! Точка, которую посчитать нельзя (запись правила того коммита не читается
//! нынешним сканом), называет причину вместо числа: пропуск молчал бы.

use crate::config::Config;
use crate::gate::debt_capacity::known_debt;
use crate::git::{self, Repo};
use crate::layout;
use dacc_journal::time;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// Сколько последних коммитов, менявших записи правил, показывает динамика.
pub(super) const POINTS: usize = 8;

/// Число записей долга в одном коммите.
pub(super) struct Point {
    /// Первые двенадцать знаков хэша коммита.
    pub(super) commit: String,
    /// Дата коммитера в формате журнала (UTC).
    pub(super) at: String,
    /// Число записей или причина, по которой оно не посчитано.
    pub(super) known: Result<usize, String>,
}

/// Долг сейчас и его динамика.
pub(super) struct Trend {
    /// Долг в рабочем дереве — число, которое видят калитка и `status`.
    pub(super) now: Result<usize, String>,
    /// Ёмкость долга из `dacc.toml`, если ключ задан.
    pub(super) capacity: Option<usize>,
    /// Что называют точки: `commits that touched doc/rule`.
    pub(super) scope: String,
    /// Точки от старых к новым.
    pub(super) points: Vec<Point>,
}

/// Долг сейчас и в последних [`POINTS`] коммитах, менявших записи правил.
pub(super) fn trend(repo: &Repo) -> Trend {
    let rules = format!("{}/rule", repo.config.doc);
    let listing = git::read(
        &repo.root,
        &[
            "log",
            "-n",
            &POINTS.to_string(),
            "--format=%H %ct",
            "--",
            &rules,
        ],
    )
    .unwrap_or_default();
    let mut commits: Vec<(String, u64)> = listing
        .lines()
        .filter_map(|line| {
            let (sha, date) = line.split_once(' ')?;
            Some((sha.to_owned(), date.parse().ok()?))
        })
        .collect();
    commits.reverse();
    let work = std::env::temp_dir().join(format!("dacc-metrics-{}", std::process::id()));
    let points = commits
        .iter()
        .map(|(sha, date)| Point {
            commit: sha.chars().take(12).collect(),
            at: time::format_unix(*date),
            known: known_at(repo, sha, &work),
        })
        .collect();
    let _ = fs::remove_dir_all(&work);
    Trend {
        now: known_debt(&repo.root, &repo.config),
        capacity: repo.config.debt_capacity,
        scope: format!("commits that touched {rules}"),
        points,
    }
}

/// Долг в дереве коммита `sha`; `work` — временный каталог выгрузки.
fn known_at(repo: &Repo, sha: &str, work: &Path) -> Result<usize, String> {
    let config = Config::read_tree(&repo.root, sha)?;
    let dir = work.join(sha.chars().take(12).collect::<String>());
    let _ = fs::remove_dir_all(&dir);
    let tree = export(repo, sha, &config, &dir)?;
    known_debt(&tree, &config)
}

/// Выгружает в `dir` то, что скан правил читает от коммита: каталог реестра,
/// настройку и файл идентификаторов долга продукта, если он назван. Возвращает
/// корень выгруженного дерева.
fn export(repo: &Repo, sha: &str, config: &Config, dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let index = dir.join("index");
    let with_index = |args: &[&str]| {
        git::command(&repo.root)
            .env("GIT_INDEX_FILE", &index)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    };
    let registry = dir.join("tree");
    let prefix = format!("--prefix={}/{}/", registry.display(), config.doc);
    let exported = with_index(&["read-tree", &format!("{sha}:{}", config.doc)])
        && with_index(&["checkout-index", "--all", &prefix]);
    let _ = fs::remove_file(&index);
    if !exported {
        return Err(format!("{} is not in the commit", config.doc));
    }
    let extra = std::iter::once(layout::CONFIG.to_owned()).chain(config.debt_ids.clone());
    for path in extra {
        if let Some(text) = git::read(&repo.root, &["show", &format!("{sha}:{path}")]) {
            let target = registry.join(&path);
            if let Some(dir) = target.parent() {
                fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
            }
            fs::write(&target, text).map_err(|error| format!("{}: {error}", target.display()))?;
        }
    }
    Ok(registry)
}
