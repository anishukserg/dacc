//! Файлы проверяемого дерева и шаг имён внешних проектов (шаг 1).

use super::{fail, start_fail, Fail, Gate};
use crate::{git, layout};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Имена внешних проектов из локального списка: без пустых строк и
/// комментариев, в том виде, в каком записаны. Нет списка — пустой список.
pub fn read_external_names(list: &Path) -> Vec<String> {
    fs::read_to_string(list)
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Пути файлов границы из текста перечня (`layout::NAMES_BOUNDARY`): по пути в
/// строке, без пустых строк и комментариев `#`. Путь совпадает целиком, не по
/// маске и не по префиксу.
pub fn parse_boundary(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Файл поиска имён не касается: он назван перечнем границы или сам перечень.
pub fn is_excepted(boundary: &BTreeSet<String>, path: &str) -> bool {
    path == layout::NAMES_BOUNDARY || boundary.contains(path)
}

impl Gate {
    /// Шаг 1: имена внешних проектов не встречаются в файлах дерева.
    pub(super) fn external_names(&mut self) -> Result<(), Fail> {
        let list = self.common_dir.join("info").join(layout::EXTERNAL_NAMES);
        let patterns: Vec<String> = read_external_names(&list)
            .iter()
            .map(|name| name.to_lowercase())
            .collect();
        if patterns.is_empty() {
            println!(
                "external names: list {} is empty or not set — step not run",
                list.display()
            );
            self.skipped.push("external names");
            return Ok(());
        }
        let broken =
            |error: std::io::Error| start_fail(format!("external name search failed: {error}"));
        // Перечень границы — из проверяемого дерева, не из рабочего: гейт коммита
        // судит по перечню своего коммита. Нет файла — нет исключений.
        let boundary = fs::read_to_string(self.tree.join(layout::NAMES_BOUNDARY))
            .map(|text| parse_boundary(&text))
            .unwrap_or_default();
        let mut hits = Vec::new();
        for file in walk(&self.tree, &self.root).map_err(broken)? {
            // Файл границы пропускается целиком, без чтения.
            if is_excepted(&boundary, &relative(&self.tree, &file).replace('\\', "/")) {
                continue;
            }
            let bytes = fs::read(&file).map_err(broken)?;
            // Двоичный файл пропускается, как у grep -I.
            if bytes.iter().take(8000).any(|&b| b == 0) {
                continue;
            }
            let text = String::from_utf8_lossy(&bytes).to_lowercase();
            if patterns.iter().any(|name| text.contains(name.as_str())) {
                hits.push(relative(&self.tree, &file));
            }
        }
        if !hits.is_empty() {
            for hit in &hits {
                println!("  external name in file: {hit}");
            }
            return Err(fail("external names in the tree (decision 9)"));
        }
        self.passed += 1;
        Ok(())
    }
}

/// Путь файла от корня дерева — для сообщений.
pub(super) fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Файлы дерева по порядку. Для рабочего дерева и подкаталога репозитория —
/// список git (`ls-files`): отслеживаемые и неигнорируемые неотслеживаемые
/// файлы, поэтому `.gitignore` уважается. Выгруженное дерево коммита лежит
/// внутри каталога git и обходится как прежде — там игнорируемых файлов нет по
/// построению, а обычный обход пропускает только `target` и `.git` по имени на
/// любом уровне, не по подстроке пути.
pub(super) fn walk(root: &Path, repo_root: &Path) -> std::io::Result<Vec<PathBuf>> {
    if root == repo_root {
        return Ok(git_files(
            repo_root,
            &[
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
            ],
        ));
    }
    if let Ok(rel) = root.strip_prefix(repo_root) {
        let rel = rel.to_string_lossy();
        // Подкаталог репозитория (например, `gate --repo <root> <dir>`): тот же
        // список git, ограниченный этим каталогом, поэтому `.gitignore` в нём
        // уважается. Каталог git не подкаталог проверки: он начинается с `.git/`.
        if !rel.is_empty() && rel != ".git" && !rel.starts_with(".git/") {
            return Ok(git_files(
                repo_root,
                &[
                    "ls-files",
                    "--cached",
                    "--others",
                    "--exclude-standard",
                    "-z",
                    "--",
                    &rel,
                ],
            ));
        }
    }

    let mut files = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                let name = entry.file_name();
                if !matches!(name.to_str(), Some("target" | ".git")) {
                    dirs.push(entry.path());
                }
            } else if kind.is_file() {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Файлы от `git ls-files` в `repo_root`: пути вывода относительны ему, поэтому
/// каждый путь пристыковывается к `repo_root`. Без вывода git — пустой список.
fn git_files(repo_root: &Path, args: &[&str]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Some(listing) = git::read(repo_root, args) {
        for path in listing.split('\0').filter(|p| !p.is_empty()) {
            files.push(repo_root.join(path));
        }
    }
    files.sort();
    files
}
