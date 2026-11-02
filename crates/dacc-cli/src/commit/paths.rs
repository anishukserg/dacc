//! Выбор путей коммита: набор по умолчанию, вложенные репозитории, пути,
//! удалённые через `git rm`.

use super::{refuse, Refusal};
use crate::{code, git};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;

/// Пути по умолчанию: изменённые и удалённые отслеживаемые файлы — рабочее
/// дерево против HEAD вместе с индексом. Переименования не склеиваются: старый
/// путь (удаление) входит в набор наравне с новым. Неотслеживаемые файлы не
/// входят. Сортировка и уникальность — для стабильного порядка.
pub(crate) fn default_paths(root: &Path) -> Vec<OsString> {
    let names = |args: &[&str]| -> Vec<String> {
        git::command(root)
            .args(["diff", "--name-only", "--no-renames", "-z"])
            .args(args)
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .split('\0')
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    // До первого коммита HEAD нет: `diff HEAD` пуст, остаётся индекс.
    let mut all = names(&["HEAD"]);
    all.extend(names(&["--cached"]));
    all.sort();
    all.dedup();
    all.into_iter().map(OsString::from).collect()
}

/// Первый вложенный репозиторий, который `git add` по этим путям записал бы
/// как gitlink. Два случая:
///
/// - путь лежит во вложенном репозитории или является им: он или его предок —
///   каталог с `.git` (каталогом или файлом рабочего дерева); называется путь;
/// - путь — каталог (`.`, `crates`), под которым лежит вложенный репозиторий:
///   называется сам репозиторий.
///
/// Сам корень не считается: `.` и начало `./` — компоненты текущего каталога,
/// а абсолютный путь внутри корня проверяется от корня. Вложенный репозиторий
/// под `.gitignore` не считается во втором случае: git его не добавит.
///
/// Граница: gitlink, уже проиндексированный и отсутствующий в HEAD, под
/// каталогом списка не ловится — `ls-files --others` не видит отслеживаемых.
pub(crate) fn nested_repository(root: &Path, paths: &[OsString]) -> Option<String> {
    named_nested(root, paths).or_else(|| nested_below(root, paths))
}

/// Первый путь, лежащий во вложенном репозитории или являющийся им.
fn named_nested(root: &Path, paths: &[OsString]) -> Option<String> {
    paths.iter().find_map(|path| {
        // Абсолютный путь внутри корня проверяется от корня: сам корень не
        // считается, а его предки лежат вне репозитория.
        let named = Path::new(path);
        let named = named.strip_prefix(root).unwrap_or(named);
        let mut prefix = PathBuf::new();
        for part in named.components() {
            // Текущий каталог — сам корень, у него `.git` есть всегда.
            if part == Component::CurDir {
                continue;
            }
            prefix.push(part);
            let dir = root.join(&prefix);
            if dir.is_dir() && dir.join(".git").exists() {
                return Some(path.to_string_lossy().into_owned());
            }
        }
        None
    })
}

/// Первый вложенный репозиторий под каталогами списка, который `git add -A`
/// принял бы к записи. Отвечает сам git: `ls-files --others --exclude-standard`
/// по тем же путям называет вложенный репозиторий записью с косой чертой в
/// конце, а игнорируемые не называет вовсе. Ничего не пишет ни в индекс, ни в
/// объекты. Сбой git — не отказ: тот же сбой остановит и сам `git add`.
fn nested_below(root: &Path, paths: &[OsString]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let out = git::command(root)
        .args(["ls-files", "--others", "--exclude-standard", "-z", "--"])
        .args(paths)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .find_map(|entry| entry.strip_suffix('/'))
        .map(str::to_owned)
}

pub(super) fn nested_refusal(path: &str) -> Refusal {
    refuse(
        2,
        code::NESTED_REPOSITORY,
        format!("{path} is (or lies in) a nested git repository: git would record it as a gitlink"),
    )
}

/// Путь удалён через `git rm`: его нет ни в рабочем дереве, ни в индексе, но он
/// есть в HEAD. Путь, неизвестный git вовсе, сюда не относится — git add
/// отвергнет его как опечатку.
pub(super) fn removed_from_index(root: &Path, path: &std::ffi::OsStr) -> bool {
    if root.join(path).exists() {
        return false;
    }
    let listed = |args: &[&str]| {
        git::command(root)
            .args(args)
            .arg("--")
            .arg(path)
            .stderr(Stdio::null())
            .output()
            .is_ok_and(|out| out.status.success() && !out.stdout.is_empty())
    };
    !listed(&["ls-files", "--cached"]) && listed(&["ls-tree", "-r", "--name-only", "HEAD"])
}
