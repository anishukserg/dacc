//! Инлайн-ссылки прозы файлов реестра (решение 24): извлечение из текста,
//! сверка одного текста и обход каталога записей.

use std::{collections::HashSet, fs, hash::BuildHasher, path::Path};

use crate::{Presence, ScanError};

/// Извлекает из прозы ссылки формы `` `[id]` `` (решение 24): обратные кавычки,
/// квадратные скобки с slug-идентификатором разметки, закрывающие обратные
/// кавычки. Только эта форма проверяется; свободное упоминание имени символа
/// ссылкой не является и не извлекается.
#[must_use]
pub fn extract_inline_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let Some(pos) = text[i..].find('`') else {
            break;
        };
        let at = i + pos;
        let after = &text[at + 1..];
        if let Some(rest) = after.strip_prefix('[') {
            if let Some(end) = rest.find(']') {
                let id = &rest[..end];
                if rest[end + 1..].starts_with('`')
                    && dacc_core::anchor_rules::check_slug_id(id).is_ok()
                {
                    links.push(id.to_owned());
                }
            }
        }
        i = at + 1;
    }
    links
}

/// Сверяет инлайн-ссылки прозы файла реестра с разметкой: несуществующий
/// якорь — отказ (решение 24).
///
/// # Errors
///
/// Инлайн-ссылка называет несуществующий якорь.
pub fn check_inline_links<S: BuildHasher>(
    text: &str,
    file: &str,
    anchors: &HashSet<&str, S>,
) -> Result<(), ScanError> {
    for id in extract_inline_links(text) {
        if !anchors.contains(id.as_str()) {
            return Err(ScanError::InlineLink {
                file: file.to_owned(),
                detail: format!(
                    "prose link `[{id}]` references an anchor that is not marked with `#[doc_anchor]`"
                ),
            });
        }
    }
    Ok(())
}

/// Сверяет инлайн-ссылки всех файлов каталога реестра (`adr` или `rfc`). Отсутствующий каталог
/// — ошибка, если он обязателен (`adr`), и пустой набор файлов, если нет (`rfc`, решение 75).
pub(crate) fn check_dir(
    dir: &Path,
    anchors: &HashSet<&str>,
    presence: Presence,
) -> Result<(), ScanError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if presence == Presence::Optional && e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(())
        }
        Err(e) => return Err(ScanError::Io(format!("{}: {e}", dir.display()))),
    };
    for entry in entries {
        let path = entry.map_err(|e| ScanError::Io(e.to_string()))?.path();
        let is_rs = path.extension().is_some_and(|e| e == "rs");
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if !is_rs || stem == "mod" {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| ScanError::Io(e.to_string()))?;
        check_inline_links(&text, &path.display().to_string(), anchors)?;
    }
    Ok(())
}
