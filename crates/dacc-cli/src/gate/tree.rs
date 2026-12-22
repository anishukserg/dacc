//! Файлы проверяемого дерева и шаг имён внешних проектов (шаг 1).

use super::{fail, start_fail, Fail, Gate};
use crate::{git, layout};
use std::collections::BTreeSet;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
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

/// Директива перечня: граница истории для `push-check`. Строка
/// `@history-boundary <полный sha коммита>`.
pub const HISTORY_DIRECTIVE: &str = "@history-boundary";

/// Разобранный перечень границы (`layout::NAMES_BOUNDARY`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Boundary {
    /// Пути файлов границы: по пути в строке. Путь совпадает целиком, не по
    /// маске и не по префиксу.
    pub paths: BTreeSet<String>,
    /// Идентификаторы путей перечня в нижнем регистре, от длинного к короткому
    /// (`path_identifiers`): имя внутри их вхождения свободно
    /// (`Scope::Identifiers`). Считаются только в `parse_boundary`, из `paths`,
    /// и больше нигде.
    pub identifiers: Vec<String>,
    /// Аргументы директив `@history-boundary` в порядке строк, как записаны.
    /// Допустима ровно одна директива с полным sha (`history_boundary`).
    pub history: Vec<String>,
}

impl Boundary {
    /// Граница истории: `Ok(None)` — директивы нет, `Ok(Some(sha))` — одна
    /// директива с полным sha в нижнем регистре, `Err` — директива записана
    /// неверно (не sha, не полный, их несколько): `push-check` отказывает, а не
    /// судит историю без границы по догадке.
    pub fn history_boundary(&self) -> Result<Option<&str>, String> {
        match self.history.as_slice() {
            [] => Ok(None),
            [id] if dacc_journal::format::is_full_object_id(id) => Ok(Some(id)),
            [id] => Err(format!(
                "{HISTORY_DIRECTIVE} wants a full lowercase commit sha, got `{id}`"
            )),
            many => Err(format!(
                "{} {HISTORY_DIRECTIVE} lines, one is allowed",
                many.len()
            )),
        }
    }

    /// Отпечаток набора идентификаторов: часть ключа кэша вердиктов `push-check`.
    /// Вердикт файла перечня зависит от набора, а блоб у коммитов с разными
    /// перечнями общий.
    pub fn identifiers_key(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.identifiers.hash(&mut hasher);
        hasher.finish()
    }
}

/// Идентификаторы пути перечня: имя файла без расширения, если в нём есть `-`
/// или `_`, в формах kebab и snake. Каталоги идентификаторами не считаются.
/// Слово без разделителя (`doc`, `journal`) тоже: такое слово стоит в чужих
/// именах и словах.
fn path_identifiers(path: &str) -> Vec<String> {
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    if !stem.contains(['-', '_']) {
        return Vec::new();
    }
    let stem = stem.to_lowercase();
    vec![stem.replace('_', "-"), stem.replace('-', "_")]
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
    let identifiers: BTreeSet<String> = boundary
        .paths
        .iter()
        .flat_map(|path| path_identifiers(path))
        .collect();
    boundary.identifiers = identifiers.into_iter().collect();
    boundary
        .identifiers
        .sort_by_key(|id| std::cmp::Reverse(id.len()));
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
    /// Файл целиком, кроме имён внутри вхождений идентификаторов границы
    /// (`Boundary::identifiers`): файл, названный в перечне.
    Identifiers,
}

/// Область поиска имён для файла с путём `path` (от корня, через `/`). Перечень
/// границы судится по комментариям и директивам, строки его путей не судятся;
/// файл, названный в перечне, судится целиком, кроме имён внутри идентификаторов границы.
/// Перечень проверяется первым: строка с его же путём не освобождает его
/// комментарии.
pub fn scope_of(boundary: &Boundary, path: &str) -> Scope {
    if path == layout::NAMES_BOUNDARY {
        Scope::Comments
    } else if boundary.paths.contains(path) {
        Scope::Identifiers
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

/// Вхождения `needle` в `text` как байтовые интервалы, в том числе
/// перекрывающиеся: после найденного начала поиск идёт с соседнего символа.
/// Один поиск вхождений и для имён, и для идентификаторов.
fn occurrences<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = Range<usize>> + 'a {
    let mut from = 0;
    std::iter::from_fn(move || {
        let start = from + text.get(from..)?.find(needle)?;
        from = start + text[start..].chars().next().map_or(1, char::len_utf8);
        Some(start..start + needle.len())
    })
}

/// Символ слага и идентификатора: ASCII `[a-z0-9_-]` (текст в нижнем регистре).
fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
}

/// Вхождение стоит само по себе: перед ним и после него край текста или не
/// символ идентификатора.
fn is_standalone(text: &str, range: &Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let before = range.start.checked_sub(1).map(|at| bytes[at]);
    let after = bytes.get(range.end).copied();
    !before.is_some_and(is_identifier_byte) && !after.is_some_and(is_identifier_byte)
}

/// Стоит ли в содержимом файла одно из имён `lowered` (в нижнем регистре). Одно
/// сравнение на шаг калитки и `push-check`, в Rust, без `git grep`: git сворачивает
/// регистр не-ASCII образца по локали процесса, а здесь регистр не зависит от
/// окружения. Двоичный файл — нулевой байт среди первых `BINARY_PROBE` —
/// пропускается. `boundary` даёт идентификаторы для `Scope::Identifiers`: имя
/// свободно, только если целиком лежит внутри одного вхождения идентификатора,
/// не приклеенного к `[a-z0-9_-]`; любое другое вхождение имени — нарушение.
pub fn has_external_name(
    bytes: &[u8],
    lowered: &[String],
    scope: Scope,
    boundary: &Boundary,
) -> bool {
    if bytes.iter().take(BINARY_PROBE).any(|&b| b == 0) {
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
        Scope::Identifiers => {
            // Как в `Whole`: имена, которых в тексте нет, интервалов не требуют.
            let present: Vec<&String> = lowered
                .iter()
                .filter(|name| text.contains(name.as_str()))
                .collect();
            if present.is_empty() {
                return false;
            }
            let counted: Vec<Range<usize>> = boundary
                .identifiers
                .iter()
                .flat_map(|id| occurrences(&text, id))
                .filter(|range| is_standalone(&text, range))
                .collect();
            present
                .into_iter()
                .flat_map(|name| occurrences(&text, name))
                .any(|name| {
                    !counted
                        .iter()
                        .any(|id| id.start <= name.start && name.end <= id.end)
                })
        }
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
            let bytes = fs::read(&file).map_err(broken)?;
            if has_external_name(&bytes, &patterns, scope, &boundary) {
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

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
