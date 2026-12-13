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

/// Директива перечня: граница истории для pre-push. Строка
/// `@history-boundary <полный sha коммита>`.
pub const HISTORY_DIRECTIVE: &str = "@history-boundary";

/// Разобранный перечень границы (`layout::NAMES_BOUNDARY`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Boundary {
    /// Пути файлов границы: по пути в строке. Путь совпадает целиком, не по
    /// маске и не по префиксу.
    pub paths: BTreeSet<String>,
    /// Аргументы директив `@history-boundary` в порядке строк, как записаны.
    /// Допустима ровно одна директива с полным sha (`history_boundary`).
    pub history: Vec<String>,
}

impl Boundary {
    /// Граница истории: `Ok(None)` — директивы нет, `Ok(Some(sha))` — одна
    /// директива с полным sha в нижнем регистре, `Err` — директива записана
    /// неверно (не sha, не полный, их несколько): pre-push отказывает, а не
    /// судит историю без границы по догадке.
    pub fn history_boundary(&self) -> Result<Option<&str>, String> {
        match self.history.as_slice() {
            [] => Ok(None),
            [id] if is_full_id(id) => Ok(Some(id)),
            [id] => Err(format!(
                "{HISTORY_DIRECTIVE} wants a full lowercase commit sha, got `{id}`"
            )),
            many => Err(format!(
                "{} {HISTORY_DIRECTIVE} lines, one is allowed",
                many.len()
            )),
        }
    }
}

/// Полный id объекта git: 40 (SHA-1) или 64 (SHA-256) шестнадцатеричных знака в
/// нижнем регистре.
fn is_full_id(text: &str) -> bool {
    matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Строка перечня, которая не путь: комментарий `#` или директива `@`. Такие
/// строки поиск имён судит (`Scope::Comments`) и не принимает за путь.
fn is_not_path(line: &str) -> bool {
    line.starts_with('#') || line.starts_with('@')
}

/// Разбирает текст перечня: пути, без пустых строк, комментариев `#` и
/// директив `@`; директивы `@history-boundary` — в `Boundary::history`.
pub fn parse_boundary(text: &str) -> Boundary {
    let mut boundary = Boundary::default();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix(HISTORY_DIRECTIVE) {
            // `@history-boundaryX` — другая, неизвестная директива, не эта.
            if rest.is_empty() || rest.starts_with(char::is_whitespace) {
                boundary.history.push(rest.trim().to_owned());
            }
        } else if !is_not_path(line) {
            boundary.paths.insert(line.to_owned());
        }
    }
    boundary
}

/// Что поиск имён судит в файле дерева или коммита.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// Файл целиком: обычный файл.
    Whole,
    /// Только строки, которые не пути (комментарии `#` и директивы `@`): сам
    /// перечень границы.
    Comments,
    /// Ничего: файл назван перечнем границы.
    Nothing,
}

/// Область поиска имён для файла с путём `path` (от корня, через `/`). Перечень
/// границы судится по комментариям и директивам, строки его путей не судятся;
/// файл, названный в перечне, не судится вовсе. Перечень проверяется первым:
/// строка с его же путём не освобождает его комментарии.
pub fn scope_of(boundary: &Boundary, path: &str) -> Scope {
    if path == layout::NAMES_BOUNDARY {
        Scope::Comments
    } else if boundary.paths.contains(path) {
        Scope::Nothing
    } else {
        Scope::Whole
    }
}

/// Имена в нижнем регистре для `has_external_name`.
pub fn lowercase_names(names: &[String]) -> Vec<String> {
    names.iter().map(|name| name.to_lowercase()).collect()
}

/// Число байт в начале файла, где ищется нулевой байт двоичного файла.
const BINARY_PROBE: usize = 8000;

/// Стоит ли в содержимом файла одно из имён `lowered` (в нижнем регистре). Одно
/// сравнение на шаг калитки и pre-push, в Rust, без `git grep`: git сворачивает
/// регистр не-ASCII образца по локали процесса, а здесь регистр не зависит от
/// окружения. Двоичный файл — нулевой байт среди первых `BINARY_PROBE` —
/// пропускается.
pub fn has_external_name(bytes: &[u8], lowered: &[String], scope: Scope) -> bool {
    if scope == Scope::Nothing || bytes.iter().take(BINARY_PROBE).any(|&b| b == 0) {
        return false;
    }
    let text = String::from_utf8_lossy(bytes).to_lowercase();
    let found = |part: &str| lowered.iter().any(|name| part.contains(name.as_str()));
    match scope {
        Scope::Whole => found(&text),
        Scope::Comments => text
            .lines()
            .filter(|line| is_not_path(line.trim()))
            .any(found),
        Scope::Nothing => false,
    }
}

/// Путь для сравнения с перечнем: разделитель `\\` заменяется только там, где он
/// разделитель (Windows). В Unix это обычный символ имени файла.
fn listed_path(relative: String) -> String {
    if cfg!(windows) {
        relative.replace('\\', "/")
    } else {
        relative
    }
}

impl Gate {
    /// Шаг 1: имена внешних проектов не встречаются в файлах дерева.
    pub(super) fn external_names(&mut self) -> Result<(), Fail> {
        let list = self.common_dir.join("info").join(layout::EXTERNAL_NAMES);
        let patterns = lowercase_names(&read_external_names(&list));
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
            let scope = scope_of(&boundary, &listed_path(relative(&self.tree, &file)));
            if scope == Scope::Nothing {
                continue;
            }
            let bytes = fs::read(&file).map_err(broken)?;
            if has_external_name(&bytes, &patterns, scope) {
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
