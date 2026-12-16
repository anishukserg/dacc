//! Скан каталогов реестра слоя знания: запись `ScannedSlug`, классы статуса и разбор файлов.

use std::{fs, path::Path};

use crate::{bypass, ScanError};

/// Запись скана слоя знания: идентификатор — slug из имени файла.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedSlug {
    /// Идентификатор документа — имя файла без расширения (`adr-2026-001`).
    pub slug: String,
    pub status: Status,
    /// Абсолютный путь к файлу.
    pub file: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    Active,
    Deprecated,
    SupersededBy,
}

/// Сканирует каталог реестра спецификаций (`rfc!`). Отсутствующий каталог — пустой реестр
/// спецификаций: git не хранит пустых каталогов (решение 75).
///
/// # Errors
///
/// Каталог не читается либо запись реестра нарушает форму.
pub fn scan_specs(dir: &Path) -> Result<Vec<ScannedSlug>, ScanError> {
    scan_slug_dir(dir, "rfc")
}

/// Сканирует каталог реестра решений (`adr!`). Каталог обязателен: реестр без единого решения
/// отказывает (решение 75), и отсутствующий каталог — ошибка ввода-вывода, а не пустой реестр.
///
/// # Errors
///
/// Каталога решений нет, он не читается либо запись реестра нарушает форму.
pub fn scan_decisions(dir: &Path) -> Result<Vec<ScannedSlug>, ScanError> {
    scan_dir(dir, "adr", Presence::Required)
}

/// Должен ли каталог реестра существовать.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Presence {
    /// Отсутствующий каталог — ошибка ввода-вывода.
    Required,
    /// Отсутствующий каталог — пустой вид записей.
    Optional,
}

/// Каталог записей вида; отсутствующий — пустой (решение 75). Все виды, кроме `adr`, необязательны.
pub(crate) fn scan_slug_dir(dir: &Path, macro_name: &str) -> Result<Vec<ScannedSlug>, ScanError> {
    scan_dir(dir, macro_name, Presence::Optional)
}

/// имя его файла (slug), а не число внутри макроса.
fn scan_dir(
    dir: &Path,
    macro_name: &str,
    presence: Presence,
) -> Result<Vec<ScannedSlug>, ScanError> {
    let mut found = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if presence == Presence::Optional && e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(found)
        }
        Err(e) => return Err(ScanError::Io(format!("{}: {e}", dir.display()))),
    };

    for entry in entries {
        let path = entry.map_err(|e| ScanError::Io(e.to_string()))?.path();
        let is_rs = path.extension().is_some_and(|e| e == "rs");
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned();
        if !is_rs || stem == "mod" {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| ScanError::Io(e.to_string()))?;
        // Ошибка называет файл целиком, а не только slug, как в `parse_slug_entry`.
        bypass::check_record(&text, &path.display().to_string())?;
        let mut decision =
            parse_slug_entry_at(&text, &stem, macro_name, &path.display().to_string())?;
        decision.file = path.display().to_string();
        found.push(decision);
    }
    found.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(found)
}

/// Разбирает один файл реестра слоя знания: находит вызов макроса
/// регистрации, извлекает статус, а идентификатор принимает из имени файла.
///
/// # Errors
///
/// Текст не разбирается, вызов макроса регистрации не найден либо запись нарушает форму.
pub fn parse_slug_entry(
    text: &str,
    module: &str,
    macro_name: &str,
) -> Result<ScannedSlug, ScanError> {
    parse_slug_entry_at(text, module, macro_name, module)
}

/// То же, что [`parse_slug_entry`], но ошибки называют `file` — путь файла, а
/// не только его slug.
fn parse_slug_entry_at(
    text: &str,
    module: &str,
    macro_name: &str,
    file: &str,
) -> Result<ScannedSlug, ScanError> {
    let parsed = syn::parse_file(text).map_err(|e| ScanError::syntax(file, text, &e))?;

    let mac = find_macro_call(&parsed, macro_name)
        .ok_or_else(|| ScanError::parse(file, format!("no {macro_name}! call found")))?;

    // Идентификатор — само имя файла, и оно обязано быть допустимым slug.
    // Инъективность отображения «slug → имя константы» гарантирует, что два
    // документа не дадут одну константу (атака E2 в слое знания).
    dacc_core::anchor_rules::check_slug_id(module)
        .map_err(|detail| ScanError::parse(file, detail))?;

    bypass::check_record(text, file)?;

    let tokens: Vec<_> = mac.tokens.clone().into_iter().collect();
    let status = extract_status(&tokens);
    Ok(ScannedSlug {
        slug: module.to_owned(),
        status,
        file: String::new(),
    })
}

/// Первый вызов макроса `macro_name` на верхнем уровне файла. Путь может быть
/// как `adr!`, так и `dacc_knowledge::adr!` — значим только последний сегмент.
pub(crate) fn find_macro_call<'a>(file: &'a syn::File, macro_name: &str) -> Option<&'a syn::Macro> {
    file.items.iter().find_map(|item| match item {
        syn::Item::Macro(m)
            if m.mac
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == macro_name) =>
        {
            Some(&m.mac)
        }
        _ => None,
    })
}

/// Разбирает один файл реестра решений: идентификатор — имя файла (slug).
///
/// # Errors
///
/// Текст не разбирается, вызов макроса не найден либо запись нарушает форму.
pub fn parse_decision(text: &str, module: &str) -> Result<ScannedSlug, ScanError> {
    parse_slug_entry(text, module, "adr")
}

/// Классификация по токенам верхнего уровня. Может ошибиться на необычной
/// записи статуса — поэтому порождённый код сверяет её с вычисленным
/// значением (`emit_refs`).
fn extract_status(tokens: &[proc_macro2::TokenTree]) -> Status {
    let idents: Vec<String> = tokens
        .iter()
        .filter_map(|t| match t {
            proc_macro2::TokenTree::Ident(i) => Some(i.to_string()),
            _ => None,
        })
        .collect();

    let after_status = idents
        .iter()
        .position(|i| i == "status")
        .and_then(|p| idents.get(p + 1..));

    match after_status.and_then(|rest| {
        rest.iter().find(|i| {
            matches!(
                i.as_str(),
                "Draft" | "Active" | "Deprecated" | "SupersededBy"
            )
        })
    }) {
        Some(s) if s == "Active" => Status::Active,
        Some(s) if s == "Deprecated" => Status::Deprecated,
        Some(s) if s == "SupersededBy" => Status::SupersededBy,
        _ => Status::Draft,
    }
}
