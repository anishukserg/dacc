//! Обратные ссылки из кода на решение (работа w-governed-by, решение 56):
//! места, где код объявляет `#[governed_by("adr-…")]`. Маркеры собирает тот же
//! скан, что строит таблицу `GOVERNED` реестра, — здесь только обход
//! исходников членов рабочего пространства по снимку `workspace.tsv`.

use super::locate::member_dirs;
use crate::code;
use crate::work::{refused, Context, Refusal};
use std::path::{Path, PathBuf};

/// Места кода (файл от корня дерева и строка атрибута), где решение `id`
/// названо маркером. Не решение — пусто, без обхода.
pub(super) fn places(context: &Context, id: &str) -> Result<Vec<(String, usize)>, Refusal> {
    if !id.starts_with("adr-") {
        return Ok(Vec::new());
    }
    let root = &context.repo.root;
    let dirs: Vec<PathBuf> = member_dirs(root, &context.repo.config)
        .into_iter()
        .map(|dir| root.join(dir))
        .filter(|dir| dir.is_dir())
        .collect();
    let roots: Vec<&Path> = dirs.iter().map(PathBuf::as_path).collect();
    let found = dacc_scan::anchors::scan_governed(&roots)
        .map_err(|error| refused(code::FILE_NOT_READ, error.to_string()))?;
    Ok(found
        .into_iter()
        .filter(|mark| mark.adr == id)
        .map(|mark| {
            let file = Path::new(&mark.file)
                .strip_prefix(root)
                .map_or(mark.file.clone(), |relative| relative.display().to_string());
            (file, mark.line as usize)
        })
        .collect())
}
