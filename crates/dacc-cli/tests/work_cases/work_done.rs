//! `work done` (ADR-2026-063, срез s-one-commit-work): работа приземляется
//! одним коммитом — содержание и события started, gate, landed вместе; landed
//! ссылается на собственный коммит значением `self`. Гарантии приземления не
//! слабеют: полный ярус калитки на дереве коммита, права профиля, RedBefore,
//! ослабление храповика, журнал только дописывается.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::work_support;

use done_support::*;
use work_support::*;

/// (a), (b), (c): один коммит несёт содержание и три события; калитка HEAD и
/// калитка поздней истории принимают `self`.
#[test]
fn done_lands_a_work_in_one_commit_with_a_self_landed() {
    let repo = done_repo("done-one-commit");
    ignore_probe_build(&repo);
    let before = commits(&repo);
    feature(&repo);

    let run = done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    );
    assert_ok(&run);
    assert_eq!(commits(&repo), before + 1, "{}", run.output());

    let files = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    for path in ["src/lib.rs", "tests/value.rs", "doc/journal.toml"] {
        assert!(
            files.lines().any(|line| line == path),
            "{path} not in {files}"
        );
    }
    let journal = journal_at_head(&repo);
    for kind in ["started", "gate", "landed"] {
        assert_eq!(
            journal
                .matches(&format!("event = \"{kind}\"\nwork = \"w-002\""))
                .count(),
            1,
            "{journal}"
        );
    }
    assert_eq!(journal.matches("commit = \"self\"").count(), 1, "{journal}");
    let message = repo.git(&["log", "-1", "--format=%B"]);
    assert!(
        message.lines().any(|line| line == "Dacc-Work: w-002"),
        "{message}"
    );
    assert!(
        state_of(&repo, "w-002").contains("landed"),
        "{}",
        state_of(&repo, "w-002")
    );

    // (b) Калитка HEAD принимает self.
    let gate = repo.tool(&["gate"]);
    assert_eq!(gate.code, 0, "{}", gate.output());
    assert!(gate.verdict().starts_with("GATE OK"), "{}", gate.output());

    // (c) Позднее несвязанное событие истории не ломает сверку self: вносящий
    // коммит находится в истории, и его дерево без журнала совпадает.
    repo.write("notes.txt", "заметка\n");
    repo.commit_work("[CHORE](cli): заметка", "w-001");
    let later = repo.tool(&["gate"]);
    assert_eq!(later.code, 0, "{}", later.output());
    assert!(later.verdict().starts_with("GATE OK"), "{}", later.output());
}

/// Выдуманное приземление `self` с чужим деревом калитка отвергает: вносящий
/// коммит найден, и дерево без журнала не равно дереву события.
#[test]
fn a_forged_self_landed_fails_the_journal_step() {
    let repo = done_repo("done-forged");
    repo.write(
        "doc/journal.toml",
        &forged_journal("0123456789abcdef0123456789abcdef01234567"),
    );
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "подделка"]);
    let run = repo.tool(&["gate"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: journal differs"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("self"), "{}", run.output());
}

/// (e): работа командой done стоит один коммит, парой commit и land — два.
#[test]
fn done_costs_one_commit_where_commit_and_land_cost_two() {
    let paired = done_repo("done-paired");
    let before = commits(&paired);
    feature(&paired);
    let commit = paired.tool(&[
        "commit",
        "-m",
        "[FEAT](cli): значение",
        "-m",
        "Dacc-Work: w-002",
        "--",
        "src/lib.rs",
        "tests/value.rs",
    ]);
    assert_ok(&commit);
    assert_ok(&paired.tool(&["work", "land", "w-002"]));
    assert_eq!(commits(&paired), before + 2);

    // Пути по умолчанию: изменённый отслеживаемый файл.
    let single = done_repo("done-single");
    let before = commits(&single);
    single.write("src/lib.rs", LIB_AFTER);
    let run = done(&single, "w-002", &["-m", "[FEAT](cli): значение"]);
    assert_ok(&run);
    assert_eq!(commits(&single), before + 1, "{}", run.output());
}

/// Установленный pre-commit: доказательство полного яруса, записанное командой,
/// пропускает повторную калитку содержимого — хук проверяет только журнал, и
/// событие self сверяется с деревом создаваемого коммита.
#[test]
fn done_passes_the_installed_pre_commit_hook() {
    let repo = done_repo("done-hook");
    with_doc_crate(&repo);
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    let before = commits(&repo);
    feature(&repo);
    let run = done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    );
    assert_ok(&run);
    assert_eq!(commits(&repo), before + 1, "{}", run.output());
    assert!(run.output().contains("already checked"), "{}", run.output());
    assert!(journal_at_head(&repo).contains("commit = \"self\""));
}

/// Хук pre-commit отказывает коммиту с приземлением `self`, чьё дерево не равно
/// дереву создаваемого коммита: приземление нельзя приписать чужому содержанию.
#[test]
fn the_hook_refuses_a_self_landed_with_a_foreign_tree() {
    let repo = done_repo("done-hook-forged");
    with_doc_crate(&repo);
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    repo.write(
        "doc/journal.toml",
        &forged_journal("0123456789abcdef0123456789abcdef01234567"),
    );
    repo.git(&["add", "doc/journal.toml"]);
    let before = commits(&repo);
    let output = common::clean("git")
        .current_dir(&repo.root)
        .args([
            "commit",
            "-q",
            "-m",
            "[CHORE](cli): подделка",
            "-m",
            "Dacc-Work: w-002",
        ])
        .output()
        .expect("git не запустился");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.status.success(), "{text}");
    assert!(text.contains("GATE FAIL: journal differs"), "{text}");
    assert!(
        text.contains("without the journal of the commit being made"),
        "{text}"
    );
    assert_eq!(commits(&repo), before);
}

/// Калитка полного яруса не прошла на дереве будущего коммита: коммита нет,
/// журнал нетронут.
#[test]
fn a_failed_gate_leaves_no_commit_and_no_journal() {
    let repo = done_repo("done-gate-fails");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    // Неформатированный код: cargo fmt --check падает.
    repo.write(
        "src/lib.rs",
        "//! Probe crate for the full gate.\npub   fn   value() -> u32 { 1 }\n",
    );
    let run = done(
        &repo,
        "w-002",
        &["-m", "[FEAT](cli): значение", "--", "src/lib.rs"],
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
    assert!(run.stdout.contains("full-tier-failed"), "{}", run.output());
    assert!(state_of(&repo, "w-002").contains("planned"));
}

/// Точка в списке путей — корень дерева, а не вложенный репозиторий: `work
/// done -- .` приземляет работу, как и `commit -- .`.
#[test]
fn done_accepts_the_dot_path() {
    let repo = done_repo("done-dot");
    let before = commits(&repo);
    feature(&repo);
    // Полный ярус собирает крейт в дереве: без игнорирования `target/` точка
    // охватила бы и сборку, а дерево изменилось бы между калиткой и коммитом.
    repo.write(".gitignore", "target/\n");
    let run = done(&repo, "w-002", &["-m", "[FEAT](cli): значение", "--", "."]);
    assert_ok(&run);
    assert_eq!(commits(&repo), before + 1, "{}", run.output());
    let files = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    for path in [
        ".gitignore",
        "src/lib.rs",
        "tests/value.rs",
        "doc/journal.toml",
    ] {
        assert!(
            files.lines().any(|line| line == path),
            "{path} not in {files}"
        );
    }
}

/// Каталог в списке путей, под которым лежит вложенный репозиторий, — отказ
/// до калитки и до записи: коммита нет, индекс и журнал нетронуты.
#[test]
fn done_refuses_a_nested_repository_below_the_dot_path() {
    let repo = done_repo("done-nested-below");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    feature(&repo);
    repo.nested_repository("vendor/inner", true);
    let run = done(&repo, "w-002", &["-m", "[FEAT](cli): значение", "--", "."]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().ends_with("[nested-repository]"),
        "{}",
        run.output()
    );
    assert!(run.verdict().contains("vendor/inner"), "{}", run.output());
    assert_eq!(head(&repo), before, "{}", run.output());
    assert_eq!(journal_at_head(&repo), journal);
    assert!(
        repo.git(&["diff", "--cached", "--name-only"]).is_empty(),
        "индекс изменён отказом"
    );
    assert!(state_of(&repo, "w-002").contains("planned"));
}

/// Путь, которого нет: отказ `git-add-failed` несёт причину от git — имя пути
/// и строку `pathspec … did not match`, как у `commit`; временный индекс
/// убран, коммита нет, журнал нетронут.
#[test]
fn done_names_the_cause_of_a_failed_git_add() {
    let repo = done_repo("done-git-add-cause");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    feature(&repo);
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "doc/review/v-test-tiers-ena",
        ],
        &[("LC_ALL", "C")],
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
    assert!(
        run.verdict().ends_with("[git-add-failed]"),
        "{}",
        run.output()
    );
    let text = run.output();
    assert!(
        text.lines().any(|line| line.contains("pathspec")
            && line.contains("doc/review/v-test-tiers-ena")
            && line.contains("did not match")),
        "{text}"
    );
    let temp_index = repo.root.join(".git").join("dacc-done-index");
    assert!(!temp_index.exists(), "временный индекс остался");
}

/// То же в `--format json`: stdout несёт разбираемый `dacc-error` с кодом
/// `git-add-failed`, а строки причины от git — stderr, как у `commit`.
#[test]
fn done_json_names_the_cause_of_a_failed_git_add_on_stderr() {
    let repo = done_repo("done-git-add-cause-json");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    feature(&repo);
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[FEAT](cli): значение",
            "--format",
            "json",
            "--",
            "src/lib.rs",
            "nope/x",
        ],
        &[("LC_ALL", "C")],
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
    let line = run.stdout.lines().next().unwrap_or_default();
    assert!(
        line.starts_with("{\"schema\": \"dacc-error\"") && line.ends_with('}'),
        "{}",
        run.output()
    );
    assert!(
        line.contains("\"code\": \"git-add-failed\""),
        "{}",
        run.output()
    );
    assert!(
        run.stderr
            .lines()
            .any(|l| l.contains("pathspec") && l.contains("nope/x")),
        "stderr: {}",
        run.stderr
    );
    assert!(!line.contains("pathspec"), "{}", run.output());
}
