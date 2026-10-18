//! Обход крейта: какие файлы `.rs` видит проверка (§5).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Пути `.rs` под каталогом корневого файла и под `tests/` от каталога крейта, отсортированные.
pub(crate) fn walk_crate(
    crate_dir: &Path,
    root_file: &Path,
    errors: &mut Vec<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    // Корневой файл, не лежащий под каталогом крейта, — не крейт: обход вышел бы наружу.
    let root_dir = match root_file.parent() {
        Some(dir) if root_file.is_relative() && !has_parent_step(dir) => dir,
        _ => {
            errors.push(format!(
                "{}: check: crate root file must be a path below the crate directory — pass `src/lib.rs`",
                root_file.display()
            ));
            return out;
        }
    };
    let Some(root_rel) = relative_text(root_dir) else {
        errors.push(format!(
            "{}: check: non-UTF-8 crate root path — rename the directory",
            root_file.display()
        ));
        return out;
    };
    // Корень в каталоге крейта (`lib.rs`): обход охватывает и `tests/`. Иначе `tests/` крейта
    // добавляется, если он ещё не внутри обхода.
    walk(
        &crate_dir.join(root_dir),
        &root_rel,
        true,
        0,
        &mut out,
        errors,
    );
    let inside = root_rel.is_empty() || root_rel == "tests" || root_rel.starts_with("tests/");
    if !inside {
        walk(&crate_dir.join("tests"), "tests", true, 0, &mut out, errors);
    }
    out.sort();
    out.dedup();
    out
}

/// В пути есть `..` или корень: он вышел бы из каталога крейта.
fn has_parent_step(path: &Path) -> bool {
    path.components().any(|c| {
        !matches!(
            c,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    })
}

/// Путь с `/` без `.`-компонентов; пустая строка для `""` и `"."`.
pub(crate) fn relative_text(path: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for c in path.components() {
        if let std::path::Component::Normal(name) = c {
            parts.push(name.to_str()?);
        }
    }
    Some(parts.join("/"))
}

fn walk(
    dir: &Path,
    rel: &str,
    top: bool,
    depth: usize,
    out: &mut Vec<String>,
    errors: &mut Vec<String>,
) {
    let shown = if rel.is_empty() { "." } else { rel };
    if depth > 64 {
        errors.push(format!(
            "{shown}: check: directory nesting is too deep — remove the symlink loop"
        ));
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if top && e.kind() == ErrorKind::NotFound => return,
        Err(e) => {
            errors.push(format!(
                "{shown}: check: cannot read directory ({:?}) — fix permissions",
                e.kind()
            ));
            return;
        }
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let Ok(name) = entry.file_name().into_string() else {
            errors.push(format!(
                "{shown}: check: non-UTF-8 file name — rename the file"
            ));
            continue;
        };
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let path = entry.path();
        // Символьная ссылка на файл читается как файл; на каталог — отказ (возможна петля).
        let Ok(meta) = fs::metadata(&path) else {
            errors.push(format!(
                "{child}: check: cannot read metadata — fix the link or permissions"
            ));
            continue;
        };
        let linked = entry.file_type().is_ok_and(|t| t.is_symlink());
        if meta.is_dir() && linked {
            errors.push(format!(
                "{child}: check: symlinked directory — replace it with a real directory"
            ));
        } else if meta.is_dir() {
            // `target/` и вложенные пакеты — не исходники этого крейта (корень в каталоге крейта).
            if name == "target" || path.join("Cargo.toml").is_file() {
                continue;
            }
            walk(&path, &child, false, depth + 1, out, errors);
        } else if name.ends_with(".rs") {
            out.push(child);
        }
    }
}
