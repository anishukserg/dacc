//! Отказы `cargo dacc init` (ADR-2026-075, работа w-project-init): каждый — до первой записи, и
//! дерево после него то же, что до: те же файлы и каталоги, пустой `git status`. Повторный запуск —
//! отказ, а не дополнение; запись, оборвавшаяся посередине, откатывается.
#![expect(
    clippy::items_after_statements,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;
mod init_support;

use common::TempRepo;
use init_support::*;
use std::fs;

/// Не дерево git: отказ с кодом, дерево не тронуто.
#[test]
fn a_tree_that_is_not_git_is_refused() {
    let repo = project("init-no-git");
    fs::remove_dir_all(repo.path(".git")).expect(".git убран");
    let before = snapshot(&repo);
    let ceiling = repo.beside("");
    let run = repo.tool_env(
        &["init"],
        &[("GIT_CEILING_DIRECTORIES", ceiling.to_str().unwrap())],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("INIT REFUSED: not a git repository"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().ends_with("[repo-not-discovered]"),
        "{}",
        run.output()
    );
    assert_untouched(&repo, &before, "не дерево git");
}

/// Каждый отказ до первой записи: код в вердикте, дерево не изменилось ни на байт.
#[test]
fn every_refusal_leaves_the_tree_untouched() {
    type Setup = fn(&TempRepo);
    let cases: [(&str, Setup, &[&str], &str); 6] = [
        (
            "dacc.toml",
            |repo| repo.write("dacc.toml", "doc = \"doc\"\n"),
            &[],
            "init-config-exists",
        ),
        (
            "registry dir",
            |repo| repo.write("doc/keep.txt", "x\n"),
            &[],
            "init-registry-exists",
        ),
        (
            "registry dir under --doc",
            |repo| repo.write("docs/keep.txt", "x\n"),
            &["--doc", "docs"],
            "init-registry-exists",
        ),
        (
            "registry path is a file",
            |repo| repo.write("doc", "not a directory\n"),
            &[],
            "init-registry-exists",
        ),
        (
            "AGENTS.md",
            |repo| repo.write("AGENTS.md", "my own directives\n"),
            &[],
            "init-agents-exists",
        ),
        (
            "user.name",
            |repo| {
                repo.git(&["config", "--unset", "user.name"]);
            },
            &[],
            "init-no-author",
        ),
    ];
    for (name, setup, words, code) in cases {
        let repo = project(&format!(
            "init-refuse-{}",
            name.replace([' ', '.', '-'], "")
        ));
        setup(&repo);
        // Файл из подготовки входит в коммит: `git status` проекта чист и до, и после.
        repo.git(&["add", "-A"]);
        repo.git(&[
            "-c",
            "user.name=prep",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "prepare",
        ]);
        let before = snapshot(&repo);
        let run = init(&repo, words);
        assert_eq!(run.code, 1, "{name}: {}", run.output());
        assert!(
            run.verdict().starts_with("INIT REFUSED: "),
            "{name}: {}",
            run.output()
        );
        assert!(
            run.verdict().ends_with(&format!("[{code}]")),
            "{name}: {}",
            run.output()
        );
        assert_untouched(&repo, &before, name);
    }
}

/// Репозиторий без коммита: приземлять первую работу не на что, и отказ называет причину.
#[test]
fn a_repository_without_a_commit_is_refused() {
    let repo = TempRepo::new("init-no-commit");
    repo.write("Cargo.toml", PACKAGE);
    let before = snapshot(&repo);
    let run = repo.tool_env(&["init"], &OFFLINE);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().ends_with("[init-no-commit]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("commit the project first"),
        "{}",
        run.output()
    );
    assert_eq!(snapshot(&repo).entries, before.entries);
}

/// Компилятор ниже минимума DACC: отказ называет версию компилятора, минимальную версию и файл
/// закрепления — существующий `rust-toolchain.toml` или `rust-toolchain`, а без файла — тот,
/// который нужно создать.
#[test]
fn a_compiler_below_the_minimum_is_refused_with_the_version_and_the_pin_file() {
    let needed = env!("CARGO_PKG_RUST_VERSION");
    /// Закрепление компилятора в сценарии: файл и его текст; пустое имя — без закрепления.
    type Pin = Option<(&'static str, &'static str)>;
    let cases: [(&str, Pin, &str); 3] = [
        ("toml", None, "raise the channel in rust-toolchain.toml"),
        (
            "plain",
            Some(("rust-toolchain", "1.97.1\n")),
            "raise the channel in rust-toolchain to",
        ),
        (
            "unpinned",
            Some(("", "")),
            "pin the compiler: create rust-toolchain.toml",
        ),
    ];
    for (name, pin, advice) in cases {
        let repo = project(&format!("init-old-compiler-{name}"));
        match pin {
            None => {}
            Some(("", _)) => {
                repo.git(&["rm", "-q", "rust-toolchain.toml"]);
                repo.git(&["commit", "-q", "-m", "unpin"]);
            }
            Some((file, text)) => {
                repo.git(&["rm", "-q", "rust-toolchain.toml"]);
                repo.write(file, text);
                repo.git(&["add", "-A"]);
                repo.git(&["commit", "-q", "-m", "pin"]);
            }
        }
        let before = snapshot(&repo);
        let path = fake_rustc(&repo, "1.97.1");
        let run = repo.tool_env(&["init"], &[("PATH", &path), OFFLINE[0]]);
        assert_eq!(run.code, 1, "{name}: {}", run.output());
        assert!(
            run.verdict().ends_with("[init-compiler-too-old]"),
            "{name}: {}",
            run.output()
        );
        assert!(
            run.verdict().contains("rustc 1.97.1"),
            "{name}: {}",
            run.output()
        );
        assert!(
            run.verdict().contains(&format!("needs {needed} or newer")),
            "{name}: {}",
            run.output()
        );
        assert!(run.verdict().contains(advice), "{name}: {}", run.output());
        assert_untouched(&repo, &before, name);
    }
}

/// Форма корневого манифеста, которую правка не узнаёт: отказ с текстом строки, которую надо
/// добавить; дерево не тронуто. Строка, добавленная человеком, узнаётся при повторном запуске.
#[test]
fn an_unknown_manifest_form_is_refused_with_the_line_to_add_and_accepted_once_added() {
    let manifest = "[workspace]\nmembers = [\n    \"a\",\n    \"b\"]\n\n[package]\nname = \"p\"\nversion = \"0.1.0\"\n";
    let repo = project_with("init-unknown-form", Some(manifest));
    let before = snapshot(&repo);
    let run = init(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().ends_with("[init-manifest-form]"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .contains("add this line to the members of the workspace by hand"),
        "{}",
        run.output()
    );
    assert!(run.verdict().contains("\"doc\","), "{}", run.output());
    assert_untouched(&repo, &before, "неузнанная форма");

    let by_hand = manifest.replace("\"b\"]", "\"b\", \"doc\"]");
    repo.write("Cargo.toml", &by_hand);
    repo.git(&["commit", "-qam", "members by hand"]);
    let again = init(&repo, &[]);
    assert_eq!(again.code, 0, "{}", again.output());
    assert_eq!(
        read(&repo, "Cargo.toml"),
        by_hand,
        "манифест правит человек, а не init"
    );
    assert!(repo.path("doc/lib.rs").is_file());
}

/// Повторный запуск — отказ, а не дополнение; дерево после первого запуска не меняется.
#[test]
fn a_second_run_is_refused_and_adds_nothing() {
    let repo = project("init-twice");
    let first = init(&repo, &[]);
    assert_eq!(first.code, 0, "{}", first.output());
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "init"]);
    let before = snapshot(&repo);
    let second = init(&repo, &[]);
    assert_eq!(second.code, 1, "{}", second.output());
    assert!(
        second.verdict().ends_with("[init-config-exists]"),
        "{}",
        second.output()
    );
    assert_untouched(&repo, &before, "повторный запуск");
    let other = init(&repo, &["--doc", "docs"]);
    assert_eq!(other.code, 1, "{}", other.output());
    assert_untouched(&repo, &before, "повторный запуск с другим каталогом");
}

/// Запись, оборвавшаяся посередине, откатывается: корневой манифест — ссылка в пустоту, его запись
/// падает после всех остальных, и в дереве не остаётся ни одного нового файла.
#[test]
fn a_write_that_fails_halfway_is_rolled_back() {
    let repo = project_with("init-rollback", None);
    std::os::unix::fs::symlink("/nonexistent-dacc-dir/Cargo.toml", repo.path("Cargo.toml"))
        .expect("ссылка создана");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "dangling manifest"]);
    let before = snapshot(&repo);
    let run = init(&repo, &[]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().ends_with("[init-not-written]"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().contains("nothing is left in the tree"),
        "{}",
        run.output()
    );
    assert_untouched(&repo, &before, "откат записи");
}

/// Компилятор, который не запускается, — отказ, а не молчаливый проход: версия неизвестна, и
/// реестр-член нечем собрать. Причина — вывод самого rustc.
#[test]
fn a_compiler_that_does_not_run_is_refused() {
    let repo = project("init-compiler-not-run");
    let before = snapshot(&repo);
    let path = fake_program(
        &repo,
        "rustc",
        "echo \"error: toolchain '1.99.1' is not installed\" >&2\nexit 1",
    );
    let run = repo.tool_env(&["init"], &[("PATH", &path), OFFLINE[0]]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().ends_with("[init-compiler-not-run]"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().contains("is not installed"),
        "{}",
        run.output()
    );
    assert_untouched(&repo, &before, "rustc не запускается");
}
