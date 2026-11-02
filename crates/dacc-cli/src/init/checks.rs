//! Отказы `cargo dacc init` (решение 75): все проверки идут до первой записи, поэтому отказ не
//! оставляет в дереве ни одного изменения. Порядок — от дешёвых к дорогим: дерево git, `dacc.toml`,
//! каталог реестра, `AGENTS.md`, автор, коммит, компилятор, форма манифеста.

use super::manifest::{self, Planned};
use crate::code;
use crate::gate::tree_command;
use crate::version;
use crate::work::{refused, Refusal};
use crate::{git, layout};
use std::fs;
use std::path::{Path, PathBuf};

/// Файлы закрепления компилятора, в порядке, в котором их ищет rustup.
const PIN_FILES: [&str; 2] = ["rust-toolchain.toml", "rust-toolchain"];

/// Что выяснили проверки и что нужно записи.
pub(super) struct Facts {
    /// Автор решения о внедрении: `user.name` git.
    pub(super) author: String,
    /// Коммит дерева: граница одобренных выдач.
    pub(super) head: String,
    /// Корневой манифест до правки: `None`, если его нет.
    pub(super) manifest_before: Option<String>,
    /// Что делать с корневым манифестом.
    pub(super) planned: Planned,
}

/// Корень дерева git, в котором запущена команда.
pub(super) fn tree_root() -> Result<PathBuf, Refusal> {
    git::read(Path::new("."), &["rev-parse", "--show-toplevel"])
        .map(PathBuf::from)
        .ok_or_else(|| {
            refused(
                code::REPO_DISCOVER,
                "not a git repository: cargo dacc init starts DACC in a git tree",
            )
        })
}

/// Все проверки до первой записи.
pub(super) fn preflight(root: &Path, doc: &str) -> Result<Facts, Refusal> {
    if root.join(layout::CONFIG).exists() {
        return Err(refused(
            code::INIT_CONFIG_EXISTS,
            format!(
                "{} already exists: the project is already kept by DACC, and init does not add to it",
                layout::CONFIG
            ),
        ));
    }
    if root.join(doc).exists() {
        return Err(refused(
            code::INIT_REGISTRY_EXISTS,
            format!("{doc} already exists: init writes a new registry and does not add to one"),
        ));
    }
    if root.join("AGENTS.md").exists() {
        return Err(refused(
            code::INIT_AGENTS_EXISTS,
            "AGENTS.md already exists: DACC generates it (cargo dacc emit all) and would overwrite your text",
        ));
    }
    let author = git::read(root, &["config", "user.name"])
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| {
            refused(
                code::INIT_NO_AUTHOR,
                "git user.name is not set: it is the author of the first decision of the registry",
            )
        })?;
    let head = git::read(root, &["rev-parse", "--verify", "-q", "HEAD^{commit}"]).ok_or_else(|| {
        refused(
            code::INIT_NO_COMMIT,
            "the repository has no commit: the first work is landed on top of a commit, so commit the project first",
        )
    })?;
    compiler(root)?;
    let manifest_before = manifest_text(root)?;
    let planned = manifest::plan(manifest_before.as_deref(), doc).map_err(|form| {
        refused(
            code::INIT_MANIFEST_FORM,
            format!(
                "{}: {}; init does not parse TOML — add this line to the members of the workspace by hand and run it again: \"{doc}\",",
                layout::MANIFEST,
                form.reason
            ),
        )
    })?;
    Ok(Facts {
        author,
        head,
        manifest_before,
        planned,
    })
}

/// Корневой манифест; `None` — его нет.
fn manifest_text(root: &Path) -> Result<Option<String>, Refusal> {
    let path = root.join(layout::MANIFEST);
    if !path.exists() {
        return Ok(None);
    }
    fs::read_to_string(&path).map(Some).map_err(|error| {
        refused(
            code::FILE_NOT_READ,
            format!("{} is not readable: {error}", layout::MANIFEST),
        )
    })
}

/// Минимальная версия компилятора: `rust-version` DACC.
fn minimum() -> (u64, u64, u64) {
    version::parse_version(env!("CARGO_PKG_RUST_VERSION")).unwrap_or((1, 0, 0))
}

/// Файл закрепления компилятора, который надо поднять: существующий, иначе `rust-toolchain.toml`.
fn pin_file(root: &Path) -> &'static str {
    PIN_FILES
        .into_iter()
        .find(|name| root.join(name).is_file())
        .unwrap_or(PIN_FILES[0])
}

/// Компилятор дерева — тот, что выберет rustup в корне, с закреплением дерева (RUSTUP_TOOLCHAIN
/// снимает `tree_command`): ниже минимума DACC реестр-член не соберётся.
fn compiler(root: &Path) -> Result<(), Refusal> {
    let minimum = minimum();
    let needed = env!("CARGO_PKG_RUST_VERSION");
    let output = tree_command("rustc", root)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .arg("--version")
        .output();
    let text = match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        Ok(output) => {
            let reason = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Err(not_run(&reason));
        }
        Err(error) => return Err(not_run(&error.to_string())),
    };
    let found = text.split_whitespace().nth(1).unwrap_or_default();
    match version::parse_version(found) {
        Some(version) if version >= minimum => Ok(()),
        _ => Err(refused(
            code::INIT_COMPILER_OLD,
            format!(
                "the compiler of this tree is rustc {found}, DACC needs {needed} or newer: {}",
                raise(root, needed)
            ),
        )),
    }
}

fn not_run(reason: &str) -> Refusal {
    refused(
        code::INIT_COMPILER_NOT_RUN,
        format!("rustc does not run in this tree, so its version is unknown: {reason}"),
    )
}

/// Что сделать с закреплением компилятора.
fn raise(root: &Path, needed: &str) -> String {
    let file = pin_file(root);
    if root.join(file).is_file() {
        format!("raise the channel in {file} to {needed}")
    } else {
        format!("pin the compiler: create {file} with channel = \"{needed}\"")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Закрепление называется по существующему файлу; нет файла — `rust-toolchain.toml`.
    #[test]
    fn the_pin_file_is_named_by_the_file_that_exists() {
        let dir = std::env::temp_dir().join(format!("dacc-init-pin-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(pin_file(&dir), "rust-toolchain.toml");
        assert!(raise(&dir, "1.99.1").starts_with("pin the compiler: create rust-toolchain.toml"));
        fs::write(dir.join("rust-toolchain"), "1.80.0\n").unwrap();
        assert_eq!(pin_file(&dir), "rust-toolchain");
        assert_eq!(
            raise(&dir, "1.99.1"),
            "raise the channel in rust-toolchain to 1.99.1"
        );
        fs::write(dir.join("rust-toolchain.toml"), "[toolchain]\n").unwrap();
        assert_eq!(pin_file(&dir), "rust-toolchain.toml");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Минимум — `rust-version` DACC; суффикс предварительной сборки не мешает сравнению.
    #[test]
    fn the_minimum_is_the_rust_version_of_dacc() {
        assert!(minimum() > (1, 0, 0), "{:?}", minimum());
        assert!(version::parse_version("1.98.0-nightly") < Some(minimum()));
    }
}
