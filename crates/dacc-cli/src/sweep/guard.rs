//! Защита пути (ADR-2026-086, п. «Шестое»): чистка удаляет файлы, и каталог сборки допускается к ней, только
//! когда он назван без обмана. Каталог — не ссылка, приведён к каноническому виду и не корень файловой
//! системы, не домашний каталог и не содержит корня репозитория; в нём есть хотя бы один профиль.

use std::fs;
use std::path::{Path, PathBuf};

/// Файл, по которому каталог узнаётся как профиль cargo.
pub(super) const FINGERPRINT: &str = ".fingerprint";

/// Каталог сборки, допущенный к чистке: канонический путь и его профили. Отказ — причина словами.
pub(super) fn admit(
    dir: &Path,
    root: &Path,
    home: Option<&Path>,
) -> Result<(PathBuf, Vec<PathBuf>), String> {
    let shown = dir.display();
    let meta =
        fs::symlink_metadata(dir).map_err(|error| format!("{shown} is not readable: {error}"))?;
    if meta.file_type().is_symlink() {
        return Err(format!("{shown} is a symbolic link"));
    }
    if !meta.is_dir() {
        return Err(format!("{shown} is not a directory"));
    }
    let canonical =
        fs::canonicalize(dir).map_err(|error| format!("{shown} is not resolved: {error}"))?;
    if canonical.parent().is_none() {
        return Err(format!("{shown} is the filesystem root"));
    }
    for (what, guarded) in [
        ("the home directory", home),
        ("the repository root", Some(root)),
    ] {
        let inside = guarded.is_some_and(|path| {
            let path = fs::canonicalize(path).unwrap_or(path.to_path_buf());
            path.starts_with(&canonical)
        });
        if inside {
            return Err(format!("{shown} is or contains {what}"));
        }
    }
    let profiles = profiles(&canonical);
    if profiles.is_empty() {
        return Err(format!("{shown} has no profile ({FINGERPRINT} directory)"));
    }
    Ok((canonical, profiles))
}

/// Настоящий каталог: не ссылка и не файл (ссылки чистка не проходит).
pub(super) fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

/// Профили каталога сборки: прямые дети-каталоги (не ссылки) с каталогом `.fingerprint` (не ссылкой).
fn profiles(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    found.retain(|path| is_real_dir(path) && is_real_dir(&path.join(FINGERPRINT)));
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sweep::tests::Build;

    fn with_profile(dir: &Path) {
        fs::create_dir_all(dir.join("debug").join(FINGERPRINT)).expect("профиль");
    }

    #[test]
    fn a_directory_with_a_profile_is_admitted_with_its_canonical_path() {
        let scratch = Build::bare("ok");
        let base = scratch.base.clone();
        let build = base.join("target");
        with_profile(&build);
        fs::create_dir_all(build.join("doc")).expect("прочее");
        let root = base.join("repo");
        let (path, profiles) = admit(&build, &root, None).expect("допущен");
        assert_eq!(path, fs::canonicalize(&build).expect("путь"));
        assert_eq!(profiles, [path.join("debug")]);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_link_is_refused_even_when_it_leads_to_a_good_directory() {
        let scratch = Build::bare("link");
        let base = scratch.base.clone();
        let build = base.join("target");
        with_profile(&build);
        let link = base.join("link");
        std::os::unix::fs::symlink(&build, &link).expect("ссылка");
        let why = admit(&link, &base.join("repo"), None).expect_err("отказ");
        assert!(why.contains("symbolic link"), "{why}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn the_filesystem_root_the_home_and_the_repository_root_are_refused() {
        let scratch = Build::bare("guarded");
        let base = scratch.base.clone();
        let repo = base.join("home").join("repo");
        let build = repo.join("target");
        with_profile(&build);
        // Профиль есть и у объемлющих каталогов, но каждый из них — защищённое место.
        with_profile(&repo);
        with_profile(&base.join("home"));
        let home = base.join("home");
        let why = admit(Path::new("/"), &repo, Some(&home)).expect_err("корень файловой системы");
        assert!(why.contains("filesystem root"), "{why}");
        let why = admit(&home, &repo, Some(&home)).expect_err("домашний каталог");
        assert!(why.contains("home directory"), "{why}");
        let why = admit(&repo, &repo, Some(&home)).expect_err("корень репозитория");
        assert!(why.contains("repository root"), "{why}");
        // Каталог, содержащий корень репозитория, — тоже.
        let why = admit(&base, &repo, None).expect_err("объемлющий каталог");
        assert!(why.contains("repository root"), "{why}");
        // Сам каталог сборки внутри репозитория допущен.
        admit(&build, &repo, Some(&home)).expect("каталог сборки внутри репозитория допущен");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_directory_without_a_profile_or_a_profile_that_is_a_link_is_refused() {
        let scratch = Build::bare("bare");
        let base = scratch.base.clone();
        let build = base.join("target");
        fs::create_dir_all(build.join("doc")).expect("каталог");
        let why = admit(&build, &base.join("repo"), None).expect_err("нет профиля");
        assert!(why.contains("no profile"), "{why}");
        let real = base.join("real");
        with_profile(&real);
        std::os::unix::fs::symlink(real.join("debug"), build.join("debug")).expect("ссылка");
        let why = admit(&build, &base.join("repo"), None).expect_err("профиль-ссылка");
        assert!(why.contains("no profile"), "{why}");
        let why = admit(&base.join("absent"), &base.join("repo"), None).expect_err("нет каталога");
        assert!(why.contains("not readable"), "{why}");
        let _ = fs::remove_dir_all(&base);
    }
}
