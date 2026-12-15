//! Помощник временных репозиториев изолирован от git-настроек разработчика:
//! глобальный `~/.gitconfig` (хуки, шаблоны, ветка по умолчанию) не меняет
//! поведение сценариев. В этом файле ровно один тест: он подменяет HOME
//! процесса, и параллельных соседей, которые это увидели бы, нет.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]

mod common;

use common::TempRepo;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Отравленный HOME: глобальный `core.hooksPath` указывает на каталог с
/// pre-commit, который всегда отказывает, а шаблон коммита — на несуществующий
/// файл.
fn poisoned_home(base: &Path) -> PathBuf {
    let home = base.join("poisoned-home");
    let hooks = home.join("hooks");
    fs::create_dir_all(&hooks).expect("каталог хуков");
    let hook = hooks.join("pre-commit");
    fs::write(&hook, "#!/bin/sh\necho poisoned-global-hook >&2\nexit 1\n").expect("хук записан");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("права хука");
    fs::write(
        home.join(".gitconfig"),
        format!(
            "[core]\n\thooksPath = {}\n[commit]\n\ttemplate = {}\n",
            hooks.display(),
            home.join("missing-template").display()
        ),
    )
    .expect(".gitconfig записан");
    home
}

#[test]
fn global_git_config_does_not_leak_into_a_temp_repo() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dacc-cli-env-isolation");
    let _ = fs::remove_dir_all(&base);
    let home = poisoned_home(&base);

    let saved_home = std::env::var_os("HOME");
    let saved_xdg = std::env::var_os("XDG_CONFIG_HOME");
    std::env::set_var("HOME", &home);
    std::env::remove_var("XDG_CONFIG_HOME");

    // Сценарий под catch_unwind: окружение восстанавливается и при падении.
    let outcome = std::panic::catch_unwind(|| {
        let repo = TempRepo::new("env-isolation");
        repo.write("file.txt", "содержимое\n");
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "-m", "[CHORE](cli): проба"]);
        assert_eq!(repo.git(&["rev-list", "--count", "HEAD"]).trim(), "1");
    });

    match saved_home {
        Some(value) => std::env::set_var("HOME", value),
        None => std::env::remove_var("HOME"),
    }
    if let Some(value) = saved_xdg {
        std::env::set_var("XDG_CONFIG_HOME", value);
    }
    let _ = fs::remove_dir_all(&base);
    if let Err(panic) = outcome {
        std::panic::resume_unwind(panic);
    }
}
