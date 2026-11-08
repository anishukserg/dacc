//! Автоматическое слияние родителей без атрибутов и драйверов (работа w-merge-loosening): запуск
//! `git merge-tree`, коммит опоры шага октопуса, закрепление атрибутов, поиск путей, у которых
//! атрибут `merge` всё же задан, и драйвера с пустым именем, который выберет закреплённое пустое
//! `merge.default`. Что из этого значит для сравнения — в [`super`].

use crate::git;
use crate::platform;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// Репозиторий и родители слияния: по ним однозначно определено автоматическое слияние.
type Key = (PathBuf, Vec<String>);

/// Автоматические слияния, найденные один раз за прогон.
fn cache() -> &'static Mutex<HashMap<Key, Merged>> {
    static CACHE: OnceLock<Mutex<HashMap<Key, Merged>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// Автоматическое слияние родителей `parents` (их не меньше двух), по очереди; `None` — его нет
/// (`git merge-tree` недоступен, родители без основы, сбой). Хранится по родителям.
pub(super) fn automatic_merge(dir: &Path, parents: &[String]) -> Option<Merged> {
    let key = (dir.to_path_buf(), parents.to_vec());
    let cache = cache();
    if let Some(hit) = cache.lock().ok().and_then(|map| map.get(&key).cloned()) {
        return Some(hit);
    }
    let mut conflicts = BTreeSet::new();
    let mut current = parents[0].clone();
    let mut tree = String::new();
    for (index, next) in parents.iter().enumerate().skip(1) {
        let step = merge_tree(dir, &current, next)?;
        conflicts.extend(step.conflicts);
        tree = step.tree;
        // Следующему слиянию нужен коммит: родители, слитые до сих пор.
        if index + 1 < parents.len() {
            current = commit_of(dir, &tree, &parents[..=index])?;
        }
    }
    let merged = Merged { tree, conflicts };
    if let Ok(mut map) = cache.lock() {
        map.insert(key, merged.clone());
    }
    Some(merged)
}

/// Итог слияния: дерево и файлы, которые git не слил сам.
#[derive(Clone, Debug)]
pub(super) struct Merged {
    pub(super) tree: String,
    pub(super) conflicts: BTreeSet<String>,
}

/// Автоматическое слияние двух коммитов, `git merge-tree --write-tree`. Код 0 — чисто, 1 —
/// конфликты, и при них первая строка вывода всё равно дерево, а следом идут имена файлов. Любой
/// другой итог, вывод не той формы (при коде 1 git печатает отказ в stderr, а stdout пуст) или
/// конфликт без имён — `None`: слияние судится против каждого родителя. Атрибуты и драйвер по
/// умолчанию закреплены ([`attribute_free`]), прочая настройка слияния — умолчаниями git, чтобы
/// результат не зависел от настройки машины.
pub(super) fn merge_tree(dir: &Path, first: &str, second: &str) -> Option<Merged> {
    let out = attribute_free(dir)?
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

/// Команда git, которая не читает атрибуты слияния и драйвер по умолчанию: `GIT_ATTR_SOURCE` —
/// пустое дерево, `core.attributesFile` — нулевое устройство, `merge.default` — пустое имя (встроенное
/// трёхстороннее слияние, пока в настройке нет драйвера с пустым именем: [`empty_named_driver`];
/// `text` перекрыл бы драйвер `merge.text.driver` настройки). `None` — пустое дерево репозитория не
/// названо.
fn attribute_free(dir: &Path) -> Option<Command> {
    let mut cmd = git::command(dir);
    cmd.args([
        "-c",
        &format!("core.attributesFile={}", platform::NULL_DEVICE),
    ])
    .args(["-c", "merge.default="])
    .env("GIT_ATTR_SOURCE", empty_tree(dir)?);
    Some(cmd)
}

/// Есть ли в настройке драйвер с пустым именем (`merge..driver`, подсекция `[merge ""]`, ключ из
/// окружения `GIT_CONFIG_KEY_<n>`): закреплённое пустое `merge.default` выбирает именно его, и он,
/// а не встроенное слияние, сливает файлы без атрибута, мимо `git check-attr`. Прочие настроенные
/// драйверы без атрибута не выбираются, и опорное дерево их не читает. `git config --get` отвечает
/// кодом 0 (ключ есть, любое значение), 1 (нет); иной код (негодная настройка) или отказ запуска —
/// `None`: настройку не прочитали, и слияние судится против каждого родителя.
pub(super) fn empty_named_driver(dir: &Path) -> Option<bool> {
    let out = attribute_free(dir)?
        .args(["config", "--get", "merge..driver"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    match out.code()? {
        0 => Some(true),
        1 => Some(false),
        _ => None,
    }
}

/// Хэш пустого дерева репозитория: у SHA-1 и SHA-256 он свой.
fn empty_tree(dir: &Path) -> Option<String> {
    let out = git::command(dir)
        .args(["hash-object", "-t", "tree", "--stdin"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let hash = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    (out.status.success() && is_oid(&hash)).then_some(hash)
}

/// Пути из `paths`, у которых атрибут `merge` задан (любое значение, кроме `unspecified`): `git
/// check-attr merge` с тем же закреплением, что у слияния ([`attribute_free`]), видит
/// `.git/info/attributes` и системный файл, которые отключить нельзя. Опорное дерево такого пути
/// могло слиться драйвером, и путь судится против каждого родителя. `None` — вывод не прочитан.
pub(super) fn attributed(dir: &Path, paths: &BTreeSet<String>) -> Option<BTreeSet<String>> {
    let out = attribute_free(dir)?
        .args(["check-attr", "-z", "merge", "--"])
        .args(paths)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    // По три поля на путь: путь, имя атрибута, значение; после последнего поля стоит NUL.
    let mut fields: Vec<&[u8]> = out.stdout.split(|byte| *byte == 0).collect();
    if fields.last().is_some_and(|last| last.is_empty()) {
        fields.pop();
    }
    let (triples, rest) = fields.as_chunks::<3>();
    if !rest.is_empty() || triples.len() != paths.len() {
        return None;
    }
    Some(
        triples
            .iter()
            .filter(|triple| triple[2] != b"unspecified")
            .map(|triple| String::from_utf8_lossy(triple[0]).into_owned())
            .collect(),
    )
}

/// Хэш объекта: 40 (SHA-1) или 64 (SHA-256) шестнадцатеричные цифры.
pub(super) fn is_oid(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}
