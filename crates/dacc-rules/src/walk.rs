//! Обход крейта: какие файлы `.rs` видит проверка (§5).
//!
//! Видны каталог корневого файла и остальные цели cargo крейта: `tests/`, `benches/`, `examples/`
//! и файл `build.rs` (работа w-walk-all-targets). Цель, которую обход не видит, не судит ни одна
//! мера, и запрещённое в ней проходит. Пути целей, которые Cargo.toml переопределяет (`path = ...`
//! у `[[bench]]`, `build = "..."`), обход не разыскивает: он идёт по раскладке по умолчанию.

use std::fs::{self, DirEntry};
use std::io::ErrorKind;
use std::path::Path;

/// Каталоги целей cargo от каталога крейта, которые обходятся вдобавок к каталогу корня.
const TARGET_DIRS: [&str; 3] = ["tests", "benches", "examples"];

/// Сценарий сборки в каталоге крейта: файл, а не каталог.
const BUILD_SCRIPT: &str = "build.rs";

/// Пути `.rs` под каталогом корневого файла, под `tests/`, `benches/` и `examples/` и файл
/// `build.rs` от каталога крейта, отсортированные.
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
    // Корень в каталоге крейта (`lib.rs`): обход охватывает весь крейт, и цели уже внутри. Иначе
    // каждая цель добавляется, если она ещё не внутри обхода; повтор снимает `dedup` ниже.
    walk(
        &crate_dir.join(root_dir),
        &root_rel,
        true,
        0,
        &mut out,
        errors,
    );
    for target in TARGET_DIRS {
        let inside = root_rel.is_empty()
            || root_rel == target
            || root_rel
                .strip_prefix(target)
                .is_some_and(|rest| rest.starts_with('/'));
        if !inside {
            walk(&crate_dir.join(target), target, true, 0, &mut out, errors);
        }
    }
    if !root_rel.is_empty() {
        build_script(crate_dir, &mut out, errors);
    }
    out.sort();
    out.dedup();
    out
}

/// `build.rs` в каталоге крейта — цель, если это файл (в том числе символьная ссылка на файл).
/// Нет такого имени — цели нет; ссылка, которую не прочесть, — ошибка, как и в каталогах.
fn build_script(crate_dir: &Path, out: &mut Vec<String>, errors: &mut Vec<String>) {
    let path = crate_dir.join(BUILD_SCRIPT);
    if fs::symlink_metadata(&path).is_err_and(|e| e.kind() == ErrorKind::NotFound) {
        return;
    }
    match fs::metadata(&path) {
        Ok(meta) if meta.is_file() => out.push(BUILD_SCRIPT.to_owned()),
        // Каталог с этим именем сценарием сборки не бывает.
        Ok(_) => {}
        Err(e) => errors.push(format!(
            "{BUILD_SCRIPT}: check: cannot read metadata ({:?}) — fix the link or permissions",
            e.kind()
        )),
    }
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
    entries.sort_by_key(DirEntry::file_name);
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
