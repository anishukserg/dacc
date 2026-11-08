//! Опорное состояние, с которым судится коммит (работа w-merge-loosening, дефект ревью
//! v-grant-landed-by-work). Ручки считают функции пары «до → после»; здесь определено «до».
//!
//! У обычного коммита «до» — его родитель. Корневой коммит сравнивать не с чем. У слияния «до» —
//! опорное дерево: автоматическое слияние его родителей, `git merge-tree --write-tree`. Ручки
//! слияния — то, чем его дерево шире опорного, теми же функциями, что у обычного коммита; слияние
//! без правок при разрешении опорного дерева не отличается ничем и ручек не даёт, а что стороны
//! внесли каждая своим коммитом и слияние лишь объединило, судится в тех коммитах. Правило
//! «слияние, равное значению одного из родителей, ничего не вносит» отменено: оно пропускало слияние,
//! разрешённое в сторону, ответвлённую до снятия права или ужесточения границы, и то, что оно
//! вернуло, не судил никто (пробы r1, b3 и b5 ревью).
//!
//! Файл, который git не слил сам (конфликт), в опорном дереве несёт метки конфликта и ничего не
//! значит: его слияние сравнивается с каждым родителем по очереди, и ручки — объединение, то есть
//! шире более узкой из сторон. Это закрытая сторона: слияние, которое лишь объединило строки обеих
//! сторон там, где git не смог слить их сам, судится и требует причины.
//!
//! Октопус: опорное дерево — автоматические слияния родителей по очереди (после каждого шага
//! нужен коммит, на который опирается следующее слияние, и он создаётся, как создаёт его
//! `git commit-tree`, без подписи и с постоянными именем и датой). Конфликт на любом шаге
//! откладывает его файлы в список слияния, как у двух родителей. Если `git merge-tree
//! --write-tree` недоступен (git до 2.38) или не дал результата (родители без общей основы, сбой),
//! всё слияние судится против каждого родителя: ручки — объединение по родителям, отказ говорит об
//! этом ([`Reference::note`]), и «наследует одну сторону — ничего» не применяется нигде.
//!
//! Опорное дерево считается только для слияния, которое трогает путь ручки ([`Scope`]), и один
//! раз за прогон: результат хранится по родителям слияния. Слияние, которое делается (индекс при
//! `MERGE_HEAD`), сравнивает индекс с автоматическим слиянием `HEAD` и вершин из `MERGE_HEAD`.
//!
//! Известный предел: `git merge-tree` читает атрибуты слияния из дерева (`merge=union` в
//! `.gitattributes`) и зовёт драйверы слияния из настройки (`merge.<имя>.driver`, например
//! драйвер журнала, который ставит `hooks install`), как и сам `git merge`; автоматическое
//! слияние, а значит и опорное дерево, зависит от них. Атрибуты — часть истории, и их правка не
//! ручка. Настройка слияния, которая меняет результат (`merge.renames`, `merge.directoryRenames`,
//! `merge.renormalize`), закреплена умолчаниями git ([`merge_tree`]).

use super::{members, ALLOW_FILE, RULES_FILE};
use crate::changelog_emit;
use crate::config::Config;
use crate::git;
use crate::layout;
use crate::workspace;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// Какие пути части сравнения судятся.
#[derive(Clone, Debug)]
enum Paths {
    All,
    /// Только пути из списка: файлы слияния, которые git не слил сам, против одного из родителей.
    Only(BTreeSet<String>),
    /// Все, кроме списка: опорное дерево, где файлы в конфликте несут метки.
    Except(BTreeSet<String>),
}

impl Paths {
    fn admits(&self, path: &str) -> bool {
        match self {
            Paths::All => true,
            Paths::Only(set) => set.contains(path),
            Paths::Except(set) => !set.contains(path),
        }
    }
}

/// Часть сравнения: ревизия или дерево «до» и пути, которые против неё судятся.
#[derive(Clone, Debug)]
struct Part {
    before: String,
    paths: Paths,
}

/// То, с чем судится коммит. Пусто — сравнивать не с чем (корневой коммит, индекс без `HEAD`) или
/// слияние не трогает пути ручек.
#[derive(Clone, Debug, Default)]
pub(super) struct Reference {
    parts: Vec<Part>,
    /// Опорного дерева нет: слияние судится против каждого родителя.
    per_parent: bool,
}

/// Одно сравнение: что было до и какие пути против этого изменены.
pub(super) struct Compared {
    pub(super) before: String,
    pub(super) changed: Vec<String>,
}

/// Какие пути слияние должно тронуть, чтобы опорное дерево понадобилось.
pub(super) enum Scope<'a> {
    /// Любая ручка: настройка, правила, долг, записи допуска, компонентов, заявок и уровней,
    /// снимок рабочего пространства, журнал изменений, корни членов. Журнал работ и прочие записи
    /// реестра ручек не несут: слияние, которое трогает их одни, опорного дерева не требует (и не
    /// запускает драйвер слияния журнала, который `git merge-tree` позвал бы).
    All(&'a Config),
    /// Выдачи прав и граница одобренных выдач.
    Grants(&'a Config),
    /// Только `dacc.toml` (граница привязки ревью).
    Settings,
}

impl Scope<'_> {
    fn admits(&self, path: &str) -> bool {
        match self {
            Scope::Settings => path == layout::CONFIG,
            Scope::Grants(config) => {
                path == layout::CONFIG || path.starts_with(&format!("{}/admission/", config.doc))
            }
            Scope::All(config) => {
                let registry = ["admission", "component", "intake", "level"]
                    .iter()
                    .any(|kind| path.starts_with(&format!("{}/{kind}/", config.doc)));
                path == layout::CONFIG
                    || path == RULES_FILE
                    || path.rsplit('/').next() == Some(ALLOW_FILE)
                    || path == changelog_emit::FILE
                    || path == format!("{}/{}", config.doc, workspace::FILE)
                    || registry
            }
        }
    }
}

impl Reference {
    /// Сравнение с одной ревизией: обычный коммит и его родитель.
    fn against(before: String) -> Reference {
        Reference {
            parts: vec![Part {
                before,
                paths: Paths::All,
            }],
            per_parent: false,
        }
    }

    /// Сравнения коммита `now` (пустая строка — индекс): что изменено против каждой части.
    /// Часть, против которой ничего не изменено, ручек не даёт и не возвращается.
    pub(super) fn compared(&self, dir: &Path, now: &str) -> Result<Vec<Compared>, String> {
        let mut out = Vec::new();
        for part in &self.parts {
            let mut changed = changed_between(dir, &part.before, now)?;
            changed.retain(|path| part.paths.admits(path));
            if !changed.is_empty() {
                out.push(Compared {
                    before: part.before.clone(),
                    changed,
                });
            }
        }
        Ok(out)
    }

    /// Приписка к ручке, которую называют человеку, если опорного дерева нет.
    pub(super) fn note(&self) -> Option<&'static str> {
        self.per_parent.then_some(
            " (judged against every parent: `git merge-tree --write-tree` gave no automatic merge)",
        )
    }
}

/// Опорное состояние коммита `commit`: родитель обычного, автоматическое слияние у слияния.
pub(super) fn of_commit(dir: &Path, commit: &str, scope: &Scope) -> Result<Reference, String> {
    let parents = git::parents(dir, commit);
    match parents.len() {
        0 => Ok(Reference::default()),
        1 => Ok(Reference::against(parents[0].clone())),
        _ => merge(dir, commit, parents, scope),
    }
}

/// Опорное состояние индекса: `HEAD` или, при идущем слиянии, автоматическое слияние `HEAD` и
/// вершин из `MERGE_HEAD`. Нет `HEAD` — сравнивать не с чем.
pub(super) fn of_index(dir: &Path, scope: &Scope) -> Result<Reference, String> {
    let Some(head) = git::read(dir, &["rev-parse", "--verify", "-q", "HEAD^{commit}"]) else {
        return Ok(Reference::default());
    };
    let heads = merge_heads(dir)?;
    if heads.is_empty() {
        return Ok(Reference::against(head));
    }
    let mut parents = vec![head];
    parents.extend(heads);
    merge(dir, "", parents, scope)
}

/// Вершины идущего слияния: строки `MERGE_HEAD`. Файл нечитаем или в нём не хэш — отказ: слияние,
/// которое делается, судят по нему, и угадывать нечем.
fn merge_heads(dir: &Path) -> Result<Vec<String>, String> {
    let Some(path) = git::read(dir, &["rev-parse", "--git-path", "MERGE_HEAD"]) else {
        return Ok(Vec::new());
    };
    let file = dir.join(path);
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{} cannot be read: {error}", file.display())),
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            if is_oid(line) {
                Ok(line.to_owned())
            } else {
                Err(format!(
                    "{} holds `{line}`, not a commit hash",
                    file.display()
                ))
            }
        })
        .collect()
}

/// Опорное состояние слияния `now` с родителями `parents`: считается, только если слияние трогает
/// путь ручки `scope` против какого-нибудь родителя (файл, равный всем родителям, равен и их
/// автоматическому слиянию), и хранится по родителям.
fn merge(dir: &Path, now: &str, parents: Vec<String>, scope: &Scope) -> Result<Reference, String> {
    if !touches(dir, &parents, now, scope)? {
        return Ok(Reference::default());
    }
    let key = (dir.to_path_buf(), parents);
    let cache = cache();
    if let Some(hit) = cache.lock().ok().and_then(|map| map.get(&key).cloned()) {
        return Ok(hit);
    }
    let made = merged(dir, &key.1);
    if !made.per_parent {
        if let Ok(mut map) = cache.lock() {
            map.insert(key, made.clone());
        }
    }
    Ok(made)
}

/// Репозиторий и родители слияния: по ним однозначно определено опорное состояние.
type Key = (PathBuf, Vec<String>);

/// Опорные состояния слияний, найденные один раз за прогон.
fn cache() -> &'static Mutex<HashMap<Key, Reference>> {
    static CACHE: OnceLock<Mutex<HashMap<Key, Reference>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// Слияние `now` отличается от какого-нибудь родителя по пути ручки `scope`.
fn touches(dir: &Path, parents: &[String], now: &str, scope: &Scope) -> Result<bool, String> {
    let mut seen = BTreeSet::new();
    for parent in parents {
        for path in changed_between(dir, parent, now)? {
            if scope.admits(&path) {
                return Ok(true);
            }
            seen.insert(path);
        }
    }
    // Вызов `check_crate!(` стоит в корне члена, а корни называет снимок рабочего пространства.
    let Scope::All(config) = scope else {
        return Ok(false);
    };
    if seen.is_empty() {
        return Ok(false);
    }
    let snapshot = format!("{}/{}", config.doc, workspace::FILE);
    let mut revisions: Vec<&str> = parents.iter().map(String::as_str).collect();
    revisions.push(now);
    Ok(revisions.iter().any(|revision| {
        git::read(dir, &["show", &format!("{revision}:{snapshot}")]).is_some_and(|text| {
            members(&text)
                .iter()
                .any(|(_, member, root)| seen.contains(&format!("{member}/{root}")))
        })
    }))
}

/// Опорное состояние слияния родителей `parents` (их не меньше двух).
fn merged(dir: &Path, parents: &[String]) -> Reference {
    let per_parent = || Reference {
        parts: parents
            .iter()
            .map(|parent| Part {
                before: parent.clone(),
                paths: Paths::All,
            })
            .collect(),
        per_parent: true,
    };
    let mut conflicts = BTreeSet::new();
    let mut current = parents[0].clone();
    let mut tree = String::new();
    for (index, next) in parents.iter().enumerate().skip(1) {
        let Some(step) = merge_tree(dir, &current, next) else {
            return per_parent();
        };
        conflicts.extend(step.conflicts);
        tree = step.tree;
        // Следующему слиянию нужен коммит: родители, слитые до сих пор.
        if index + 1 < parents.len() {
            let Some(commit) = commit_of(dir, &tree, &parents[..=index]) else {
                return per_parent();
            };
            current = commit;
        }
    }
    let mut parts = vec![Part {
        before: tree,
        paths: if conflicts.is_empty() {
            Paths::All
        } else {
            Paths::Except(conflicts.clone())
        },
    }];
    if !conflicts.is_empty() {
        parts.extend(parents.iter().map(|parent| Part {
            before: parent.clone(),
            paths: Paths::Only(conflicts.clone()),
        }));
    }
    Reference {
        parts,
        per_parent: false,
    }
}

/// Итог слияния двух коммитов: дерево и файлы, которые git не слил сам.
struct Merged {
    tree: String,
    conflicts: BTreeSet<String>,
}

/// Автоматическое слияние двух коммитов, `git merge-tree --write-tree`. Код 0 — чисто, 1 —
/// конфликты, и при них первая строка вывода всё равно дерево, а следом идут имена файлов. Любой
/// другой итог, вывод не той формы (при коде 1 git печатает отказ в stderr, а stdout пуст) или
/// конфликт без имён — `None`: слияние судится против каждого родителя. Настройка слияния закреплена
/// умолчаниями git, чтобы результат не зависел от настройки машины.
fn merge_tree(dir: &Path, first: &str, second: &str) -> Option<Merged> {
    let out = git::command(dir)
        .args(["-c", "merge.renames=true"])
        .args(["-c", "merge.directoryRenames=conflict"])
        .args(["-c", "merge.renormalize=false"])
        .args(["merge-tree", "--write-tree", "--name-only", "--no-messages"])
        .args(["-z", first, second])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let code = out.status.code()?;
    let mut fields = out.stdout.split(|byte| *byte == 0);
    let tree = std::str::from_utf8(fields.next()?)
        .ok()
        .filter(|tree| is_oid(tree))?
        .to_owned();
    let conflicts: BTreeSet<String> = fields
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect();
    match (code, conflicts.is_empty()) {
        (0, true) | (1, false) => Some(Merged { tree, conflicts }),
        _ => None,
    }
}

/// Коммит дерева `tree` с родителями `parents`: опора следующего шага октопуса. Без подписи (у
/// `git commit-tree` она только по флагу), с постоянными именем и датой: тот же вход даёт тот же
/// объект.
fn commit_of(dir: &Path, tree: &str, parents: &[String]) -> Option<String> {
    let mut cmd: Command = git::command(dir);
    cmd.args(["commit-tree", tree, "-m", "dacc: automatic merge"]);
    for parent in parents {
        cmd.args(["-p", parent]);
    }
    let out = cmd
        .envs([
            ("GIT_AUTHOR_NAME", "dacc"),
            ("GIT_AUTHOR_EMAIL", "dacc@localhost"),
            ("GIT_AUTHOR_DATE", "@0 +0000"),
            ("GIT_COMMITTER_NAME", "dacc"),
            ("GIT_COMMITTER_EMAIL", "dacc@localhost"),
            ("GIT_COMMITTER_DATE", "@0 +0000"),
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let hash = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    (out.status.success() && is_oid(&hash)).then_some(hash)
}

/// Хэш объекта: 40 (SHA-1) или 64 (SHA-256) шестнадцатеричные цифры.
fn is_oid(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Пути, которые `now` меняет против `before`; `now` пустая строка — индекс. `before` — коммит или
/// дерево. Единственное чтение разности для всех ручек: что судится, то и покрывается.
pub(super) fn changed_between(dir: &Path, before: &str, now: &str) -> Result<Vec<String>, String> {
    let mut cmd = git::command(dir);
    if now.is_empty() {
        cmd.args(["diff", "--cached", "--name-only", "--no-renames", "-z"]);
        cmd.args([before, "--"]);
    } else {
        cmd.args(["diff-tree", "--no-commit-id", "--name-only", "--no-renames"]);
        cmd.args(["-r", "-z", before, now]);
    }
    let what = if now.is_empty() { "the index" } else { now };
    let out = cmd
        .output()
        .map_err(|error| format!("git did not start: {error}"))?;
    if !out.status.success() {
        return Err(format!("changed paths of {what} cannot be read"));
    }
    Ok(out
        .stdout
        .split(|&byte| byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect())
}

#[cfg(test)]
#[path = "reference_tests.rs"]
mod tests;
