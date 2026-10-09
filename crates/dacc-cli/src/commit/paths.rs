//! Выбор путей коммита: набор по умолчанию, вложенные репозитории, пути,
//! удалённые через `git rm`.

use super::{refuse, Refusal};
use crate::{code, git};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// Пути по умолчанию: изменённые и удалённые отслеживаемые файлы — рабочее
/// дерево против HEAD вместе с индексом. Переименования не склеиваются: старый
/// путь (удаление) входит в набор наравне с новым. Неотслеживаемые файлы не
/// входят. Сортировка и уникальность — для стабильного порядка.
pub(super) fn default_paths(root: &Path) -> Vec<OsString> {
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

/// Первый путь, лежащий во вложенном репозитории или являющийся им: он или
/// его предок — каталог с `.git` (каталогом или файлом рабочего дерева).
/// Сам корень не считается.
pub(super) fn nested_repository(root: &Path, paths: &[OsString]) -> Option<String> {
    paths.iter().find_map(|path| {
        let mut prefix = PathBuf::new();
        for part in Path::new(path).components() {
            prefix.push(part);
            let dir = root.join(&prefix);
            if dir.is_dir() && dir.join(".git").exists() {
                return Some(path.to_string_lossy().into_owned());
            }
        }
        None
    })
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
