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
//! всё слияние судится против каждого родителя: ручки — объединение по родителям, отказ называет
//! причину ([`Reference::note`]), и «наследует одну сторону — ничего» не применяется нигде. Так же
//! судится слияние, если не ответили `git check-attr` и `git config --get merge..driver` или если
//! в настройке есть драйвер с пустым именем (см. ниже).
//!
//! Опорное дерево считается только для слияния, которое трогает путь ручки ([`Scope`]), и один
//! раз за прогон: результат хранится по родителям слияния. Слияние, которое делается (индекс при
//! `MERGE_HEAD`), сравнивает индекс с автоматическим слиянием `HEAD` и вершин из `MERGE_HEAD`.
//!
//! Атрибуты и драйверы слияния. Автоматическое слияние читается без них: `git merge-tree` берёт
//! атрибут `merge` из выгрузки, `.git/info/attributes` и `core.attributesFile`, а драйвер по
//! умолчанию из `merge.default`, и слияние с `merge=union` или `merge=ours` совпадало бы с опорным
//! деревом, которое читало тот же атрибут: правка, внесённая атрибутом, ручки не давала, а вердикт
//! о старом слиянии менялся с выгрузкой HEAD (находка 1 ревью v-merge-loosening, проба b1).
//! Закреплено (`automatic::attribute_free`; значения измерены на git 2.55): `GIT_ATTR_SOURCE` —
//! пустое дерево (выгрузка и `.gitattributes` в дереве не читаются; git с 2.41, прежний git
//! переменную не знает), `-c core.attributesFile` — нулевое устройство, `-c merge.default=` —
//! пустое имя вместо драйвера. `merge.default=text` не годится: драйвер `merge.text.driver` из
//! настройки ищется прежде встроенного и перекрыл бы его. `.git/info/attributes` и системный файл
//! атрибутов флагом не отключить: перед доверием к опорному дереву `git check-attr merge` с тем же
//! закреплением ([`automatic::attributed`]) называет пути ручек, у которых атрибут задан (на любом
//! git, а на git до 2.41 это видит и атрибуты выгрузки), и такой файл судится против каждого
//! родителя, как файл в конфликте. Драйвер из настройки (`merge.<имя>.driver`), на который не
//! указывает ни один атрибут, не вызывается, кроме одного: пустое имя из `merge.default=` git
//! ищет среди драйверов настройки, как любое другое, и `merge..driver` (подсекция `[merge ""]` в
//! файле, ключ `GIT_CONFIG_KEY_<n>` в окружении) решил бы файл без атрибута, мимо `git check-attr`.
//! Имя, которого настройка не перекроет, выбрать нельзя, и снять ключ флагом нельзя: перед опорным
//! деревом `git config --get merge..driver` ([`automatic::empty_named_driver`]) ищет такой драйвер,
//! и слияние судится против каждого родителя; прочие настроенные драйверы (`merge.text.driver`,
//! драйвер журнала проекта) без атрибута не выбираются, и запасного пути не дают. Вердикт о слиянии
//! не зависит от выгрузки HEAD на git с 2.41; на git до 2.41, который `GIT_ATTR_SOURCE` не знает,
//! зависит, но только в закрытую сторону: `git check-attr` видит атрибут выгрузки и переводит файл
//! из опорного дерева в сравнение с родителями, а обратного перехода нет. Прочая настройка
//! слияния, которая меняет результат (`merge.renames`, `merge.directoryRenames`,
//! `merge.renormalize`), закреплена умолчаниями git ([`automatic::merge_tree`]).

use super::members;
use crate::changelog_emit;
use crate::config::Config;
use crate::git;
use crate::layout;
use crate::rules_emit::{ALLOW_FILE, RULES_FILE};
use crate::workspace;
use std::collections::BTreeSet;
use std::path::Path;

mod automatic;
use automatic::{attributed, automatic_merge, empty_named_driver, is_oid, Merged};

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
    /// Опорного дерева нет, слияние судится против каждого родителя; текст — причина для приписки.
    per_parent: Option<&'static str>,
}

/// Причины, по которым опорного дерева нет (приписка к ручке, [`Reference::note`]).
const NO_MERGE: &str =
    " (judged against every parent: `git merge-tree --write-tree` gave no automatic merge)";
const NO_ATTRIBUTES: &str = " (judged against every parent: `git check-attr merge` gave no answer)";
const EMPTY_DRIVER: &str = " (judged against every parent: the configuration holds a merge driver with an empty name, `merge..driver`, which the automatic merge would run)";
const NO_CONFIG: &str =
    " (judged against every parent: `git config --get merge..driver` gave no answer)";

/// Одно сравнение: что было до и какие пути против этого изменены.
pub(super) struct Compared {
    pub(super) before: String,
    pub(super) changed: Vec<String>,
}

/// Какие пути слияние должно тронуть, чтобы опорное дерево понадобилось.
pub(super) enum Scope<'a> {
    /// Любая ручка: настройка, правила, долг, записи допуска, компонентов, заявок и уровней,
    /// снимок рабочего пространства, журнал изменений, корни членов, защищённые файлы правил
    /// качества (`quality`: умолчание, `quality_files`, `quality_baselines`, манифесты). Журнал работ и прочие записи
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
                    || super::quality::protects(path, config)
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
            per_parent: None,
        }
    }

    /// Опорного дерева нет по причине `cause`: слияние родителей `parents` судится против каждого
    /// из них.
    fn per_parent(parents: &[String], cause: &'static str) -> Reference {
        Reference {
            parts: parents
                .iter()
                .map(|parent| Part {
                    before: parent.clone(),
                    paths: Paths::All,
                })
                .collect(),
            per_parent: Some(cause),
        }
    }

    /// Опорное дерево слияния родителей `parents`; файл в конфликте (или с атрибутом слияния) в нём
    /// не значит ничего и сравнивается с каждым родителем.
    fn automatic(parents: &[String], merged: Merged) -> Reference {
        let Merged { tree, conflicts } = merged;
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
            per_parent: None,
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
        self.per_parent
    }
}

/// Опорное состояние коммита `commit`: родитель обычного, автоматическое слияние у слияния.
pub(super) fn of_commit(dir: &Path, commit: &str, scope: &Scope) -> Result<Reference, String> {
    let parents = git::parents(dir, commit);
    match parents.len() {
        0 => Ok(Reference::default()),
        1 => Ok(Reference::against(parents[0].clone())),
        _ => merge(dir, commit, &parents, scope),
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
    merge(dir, "", &parents, scope)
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
/// автоматическому слиянию).
fn merge(dir: &Path, now: &str, parents: &[String], scope: &Scope) -> Result<Reference, String> {
    let knobs = knob_paths(dir, parents, now, scope)?;
    if knobs.is_empty() {
        return Ok(Reference::default());
    }
    Ok(reference_of(dir, parents, &knobs))
}

/// Опорное состояние слияния родителей `parents`, которое трогает пути ручек `knobs`: автоматическое
/// слияние без атрибутов, а пути, у которых атрибут `merge` всё же задан, наравне с файлами в
/// конфликте. Драйвер с пустым именем в настройке (его выбирает закреплённое пустое `merge.default`,
/// а атрибута нет), нет автоматического слияния или не прочитаны настройка и атрибуты — судится
/// каждый родитель.
fn reference_of(dir: &Path, parents: &[String], knobs: &BTreeSet<String>) -> Reference {
    match empty_named_driver(dir) {
        Some(false) => {}
        Some(true) => return Reference::per_parent(parents, EMPTY_DRIVER),
        None => return Reference::per_parent(parents, NO_CONFIG),
    }
    let Some(mut merged) = automatic_merge(dir, parents) else {
        return Reference::per_parent(parents, NO_MERGE);
    };
    let Some(attributed) = attributed(dir, knobs) else {
        return Reference::per_parent(parents, NO_ATTRIBUTES);
    };
    merged.conflicts.extend(attributed);
    Reference::automatic(parents, merged)
}

/// Пути ручек `scope`, которые слияние `now` меняет против какого-нибудь родителя. Пусто — слияние
/// ручек не трогает, и опорное дерево не нужно.
fn knob_paths(
    dir: &Path,
    parents: &[String],
    now: &str,
    scope: &Scope,
) -> Result<BTreeSet<String>, String> {
    let (mut knobs, mut others) = (BTreeSet::new(), BTreeSet::new());
    for parent in parents {
        for path in changed_between(dir, parent, now)? {
            if scope.admits(&path) {
                knobs.insert(path);
            } else {
                others.insert(path);
            }
        }
    }
    // Вызов `check_crate!(` стоит в корне члена, а корни называет снимок рабочего пространства.
    let Scope::All(config) = scope else {
        return Ok(knobs);
    };
    if others.is_empty() {
        return Ok(knobs);
    }
    let snapshot = format!("{}/{}", config.doc, workspace::FILE);
    let mut revisions: Vec<&str> = parents.iter().map(String::as_str).collect();
    revisions.push(now);
    for revision in revisions {
        let Some(text) = git::read(dir, &["show", &format!("{revision}:{snapshot}")]) else {
            continue;
        };
        for (_, member, root) in members(&text) {
            let path = format!("{member}/{root}");
            if others.contains(&path) {
                knobs.insert(path);
            }
        }
    }
    Ok(knobs)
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
