//! Инлайн-ссылки прозы файлов реестра (решение 24): обход каталога записей.
//! Сверка одного текста — [`crate::check_inline_links`].

use std::{collections::HashSet, fs, path::Path};

use crate::{check_inline_links, ScanError};

/// Сверяет инлайн-ссылки всех файлов каталога реестра (`adr` или `rfc`).
pub(crate) fn check_dir(dir: &Path, anchors: &HashSet<&str>) -> Result<(), ScanError> {
    let entries =
        fs::read_dir(dir).map_err(|e| ScanError::Io(format!("{}: {e}", dir.display())))?;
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
