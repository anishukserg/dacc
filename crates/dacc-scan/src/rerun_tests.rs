//! Тесты перезапуска build.rs: пути реестра и состояние репозитория.

mod cases {
    use super::super::*;
    use std::fs;

    /// Каталог сценария в TMPDIR; GIT_* не утекают в дочерние git.
    fn case_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dacc-rerun-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn run_git(dir: &Path, args: &[&str]) {
        let mut command = std::process::Command::new("git");
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                command.env_remove(key);
            }
        }
        let output = command.current_dir(dir).args(args).output().unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// Перезапуск объявляется по путям реестра и исходников относительно
    /// `registry_dir`, а не голыми именами относительно текущего каталога. Объявлены `adr`
    /// (обязателен) и те необязательные пути, что есть; отсутствующий не объявлен — Cargo считал
    /// бы его изменённым при каждой сборке (решение 75).
    #[test]
    fn registry_reruns_are_resolved_against_the_registry_dir() {
        let root = case_dir("registry-paths");
        let src = root.join("product/src");
        fs::create_dir_all(root.join("thrust")).unwrap();
        fs::write(root.join("journal.toml"), "").unwrap();
        let paths = registry_rerun_paths(&root, &[src.as_path()]);
        assert!(paths.contains(&root.join("adr")), "{paths:?}");
        assert!(paths.contains(&root.join("thrust")), "{paths:?}");
        assert!(paths.contains(&root.join("journal.toml")), "{paths:?}");
        assert!(paths.contains(&root), "{paths:?}");
        assert!(paths.contains(&src), "{paths:?}");
        for absent in ["rfc", "slice", "work", "journal"] {
            assert!(!paths.contains(&root.join(absent)), "{absent}: {paths:?}");
        }
        assert!(
            paths.iter().all(|path| path.is_absolute()),
            "относительный путь указал бы на каталог сборки: {paths:?}"
        );
    }

    /// Вне репозитория следить не за чем, и это не ошибка.
    #[test]
    fn head_reruns_outside_a_repository_are_empty() {
        let root = case_dir("no-repo");
        // TMPDIR может лежать внутри чужого репозитория: GIT_CEILING_DIRECTORIES
        // здесь не нужен, достаточно каталога, который git не знает.
        if git_output(&root, &["rev-parse", "--git-dir"]).is_some() {
            return;
        }
        assert_eq!(head_rerun_paths(&root), Vec::<PathBuf>::new());
        assert!(commit_constant(&root).contains("= \"\";"));
    }

    /// Коммит меняет `HEAD` или ветку, на которую он указывает; в связанном
    /// рабочем дереве `.git` — файл, а ветка лежит в общем каталоге.
    #[test]
    fn head_reruns_follow_the_branch_in_main_and_linked_worktrees() {
        let root = case_dir("head");
        let main = root.join("main");
        fs::create_dir_all(&main).unwrap();
        run_git(&main, &["init", "-q", "-b", "trunk"]);
        run_git(&main, &["config", "user.name", "selftest"]);
        run_git(&main, &["config", "user.email", "selftest@localhost"]);
        run_git(&main, &["config", "commit.gpgsign", "false"]);
        run_git(&main, &["commit", "-q", "--allow-empty", "-m", "first"]);
        let main = fs::canonicalize(&main).unwrap();

        let paths = head_rerun_paths(&main);
        assert!(paths.contains(&main.join(".git/HEAD")), "{paths:?}");
        assert!(
            paths.contains(&main.join(".git/refs/heads/trunk")),
            "{paths:?}"
        );
        assert!(paths.iter().all(|path| path.exists()), "{paths:?}");

        // Ветка только в packed-refs: вместо отсутствующего файла — каталог.
        run_git(&main, &["pack-refs", "--all", "--prune"]);
        let paths = head_rerun_paths(&main);
        assert!(paths.contains(&main.join(".git/packed-refs")), "{paths:?}");
        assert!(paths.iter().all(|path| path.exists()), "{paths:?}");
        assert!(paths.contains(&main.join(".git/refs/heads")), "{paths:?}");

        let linked = root.join("linked");
        run_git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "side",
                linked.to_str().unwrap(),
            ],
        );
        let linked = fs::canonicalize(&linked).unwrap();
        assert!(linked.join(".git").is_file());
        let paths = head_rerun_paths(&linked);
        assert!(
            paths.contains(&main.join(".git/worktrees/linked/HEAD")),
            "{paths:?}"
        );
        assert!(paths.iter().all(|path| path.exists()), "{paths:?}");
        assert!(
            paths
                .iter()
                .any(|path| path.starts_with(main.join(".git/refs/heads"))),
            "{paths:?}"
        );
        let commit = commit_constant(&linked);
        assert!(!commit.contains("= \"\";"), "{commit}");
    }
}
