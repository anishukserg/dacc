//! Где крейт и где корень рабочего пространства.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Каталог крейта: `CARGO_MANIFEST_DIR` (его задаёт cargo), а без него — ближайший
/// вверх от файла вызова каталог с `Cargo.toml`. Файл вызова обязан лежать внутри
/// каталога крейта: иначе проверялся бы чужой крейт.
pub(crate) fn crate_dir(call_file: &Path) -> Result<PathBuf, String> {
    // Путь файла вызова rustc получает от cargo относительным к своему
    // рабочему каталогу.
    let call_file = if call_file.is_absolute() {
        call_file.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| {
                format!(
                    "check_crate! cannot read the current directory ({:?})",
                    e.kind()
                )
            })?
            .join(call_file)
    };
    let call_file = fs::canonicalize(&call_file).map_err(|e| {
        format!(
            "{}: check_crate! cannot resolve the call file ({:?})",
            call_file.display(),
            e.kind()
        )
    })?;
    let dir = match std::env::var_os("CARGO_MANIFEST_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => call_file
            .ancestors()
            .skip(1)
            .find(|dir| dir.join("Cargo.toml").is_file())
            .map(Path::to_path_buf)
            .ok_or_else(|| {
                format!(
                    "{}: check_crate! found no Cargo.toml above the call file",
                    call_file.display()
                )
            })?,
    };
    let canonical = fs::canonicalize(&dir).map_err(|e| {
        format!(
            "{}: check_crate! cannot resolve the crate directory ({:?})",
            dir.display(),
            e.kind()
        )
    })?;
    if !call_file.starts_with(&canonical) {
        return Err(format!(
            "{}: check_crate! must be called in the crate's own source, under {}",
            call_file.display(),
            canonical.display()
        ));
    }
    // Каталог возвращается в том виде, в каком его дал cargo: от него строятся
    // пути включаемых проекций.
    Ok(dir)
}

/// Корень рабочего пространства: ближайший вверх от крейта (включая сам крейт)
/// каталог, чей `Cargo.toml` содержит таблицу `[workspace]`; без него — каталог
/// крейта.
pub(crate) fn workspace_root(crate_dir: &Path) -> Result<PathBuf, String> {
    for dir in crate_dir.ancestors() {
        let manifest = dir.join("Cargo.toml");
        match fs::read_to_string(&manifest) {
            Ok(text) if has_workspace_table(&text) => return Ok(dir.to_path_buf()),
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "{}: cannot read ({:?}) — fix permissions or encoding",
                    manifest.display(),
                    error.kind()
                ));
            }
        }
    }
    Ok(crate_dir.to_path_buf())
}

/// В манифесте есть таблица `[workspace]` или её подтаблица. Разбор построчный:
/// заголовок таблицы стоит в начале строки, комментарий после него допустим.
pub(crate) fn has_workspace_table(manifest: &str) -> bool {
    manifest.lines().any(|line| {
        let header = line.trim();
        let header = header.split('#').next().unwrap_or("").trim_end();
        header == "[workspace]" || header.starts_with("[workspace.")
    })
}
