//! Инструмент новее дерева работает в пределах major (ADR-2026-076, работа
//! w-tool-tree-compat): закрепление `dacc-work` ниже версии инструмента, того же major и не
//! ниже 1.1 — не отказ, а порождённые файлы такого дерева ведёт версия закрепления. Их читает
//! закреплённая сборка (`dacc-scan`, `check_crate!`), а форма может меняться между выпусками,
//! поэтому инструмент новее дерева их не перепорождает (`commit`, `work done`), не судит их
//! свежесть (шаги калитки, `status`, `emit --check`) и не пишет (`emit`). Файлы проекта
//! (`regen_command`) перепорождает его команда, как обычно.
//!
//! Версию инструмента подменяет переменная `DACC_TEST_TOOL_VERSION`: она есть только в
//! отладочной сборке, а тесты запускают отладочный бинарь. Дерево здесь — маленький репозиторий
//! без сборки; сквозной тест с настоящей сборкой образца — `tool_tree_compat_e2e.rs`.
//!
//! Чего тест не доказывает: что закреплённая сборка читает файлы, не тронутые инструментом
//! (это делает сквозной тест).
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::compat_support;
use crate::regen_support;

use compat_support::*;
use regen_support::*;

/// Новый код отказа `emit` при дереве старше инструмента.
const PINNED_CODE: &str = "generated-by-pin";

/// Контроль: те же файлы под инструментом версии дерева устарели. Без него тесты ниже
/// проверяли бы дерево, которому порождение и так нечего менять. Версия инструмента задана
/// явно (`PIN`), а не версией сборки: выпуск не должен менять смысл контроля.
#[test]
fn the_same_files_are_stale_under_a_tool_of_the_pin() {
    let repo = pinned_repo("compat-control");
    let status = repo.tool_env(&["status"], &[("DACC_TEST_TOOL_VERSION", PIN)]);
    assert_eq!(status.code, 0, "{}", status.output());
    for path in [
        "AGENTS.md",
        "doc/workspace.tsv",
        "dacc.rules",
        "CHANGELOG.md",
    ] {
        assert!(status.stdout.contains(path), "{path}: {}", status.output());
    }
    assert!(
        status.stdout.contains("cargo dacc emit"),
        "{}",
        status.output()
    );
    let check = repo.tool_env(
        &["emit", "all", "--check"],
        &[("DACC_TEST_TOOL_VERSION", PIN)],
    );
    assert_eq!(check.code, 1, "{}", check.output());
}

/// `status` не называет такие файлы устаревшими и не советует `emit`: строка говорит, что
/// порождённое ведёт версия закрепления, и называет обе версии.
#[test]
fn status_hands_the_generated_files_to_the_pin() {
    let repo = pinned_repo("compat-status");
    let status = newer(&repo, &["status"]);
    assert_eq!(status.code, 0, "{}", status.output());
    assert_eq!(status.verdict(), "STATUS OK (clean)", "{}", status.output());
    assert!(status.stdout.contains("stale: none"), "{}", status.output());
    assert!(!status.stdout.contains("emit"), "{}", status.output());
    let line = status
        .stdout
        .lines()
        .find(|line| line.starts_with("generated:"))
        .unwrap_or_else(|| panic!("нет строки generated: {}", status.output()));
    assert!(line.contains("pinned version 1.1.0"), "{line}");
    assert!(line.contains("the tool is 1.2.0"), "{line}");
    assert!(
        status.stdout.contains("next: cargo dacc work next"),
        "{}",
        status.output()
    );

    let json = newer(&repo, &["status", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(json.stdout.contains("\"stale\": []"), "{}", json.output());
    assert!(
        json.stdout.contains(
            "\"generated\": {\"led_by\": \"pin\", \"pin\": \"1.1.0\", \"tool\": \"1.2.0\"}"
        ),
        "{}",
        json.output()
    );
}

/// Дерево с тем же закреплением, что у инструмента, ответа `status` не меняет ни на байт.
#[test]
fn status_is_unchanged_when_the_tool_and_the_pin_agree() {
    let repo = pinned_repo("compat-status-same");
    let status = repo.tool_env(&["status"], &[("DACC_TEST_TOOL_VERSION", PIN)]);
    assert_eq!(status.code, 0, "{}", status.output());
    assert!(!status.stdout.contains("generated:"), "{}", status.output());
    assert!(
        status
            .stdout
            .contains("AGENTS.md is stale: cargo dacc emit all"),
        "{}",
        status.output()
    );
    let json = repo.tool_env(
        &["status", "--format", "json"],
        &[("DACC_TEST_TOOL_VERSION", PIN)],
    );
    assert!(!json.stdout.contains("\"generated\""), "{}", json.output());
}

/// `commit` под инструментом новее дерева не пишет ничего из порождаемого и называет это
/// одной строкой; тот же коммит под инструментом закрепления перепорождает файлы (контроль).
#[test]
fn commit_leaves_the_generated_files_to_the_pin() {
    let repo = pinned_repo("compat-commit");
    let before = generated(&repo);
    repo.write("tracked.txt", "two\n");
    let run = newer(
        &repo,
        &["commit", "-m", SUBJECT, "-m", TRAILER, "--", "tracked.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        !run.stdout
            .lines()
            .any(|line| line.starts_with("regenerated:")),
        "{}",
        run.output()
    );
    assert_eq!(files_of_head(&repo), ["tracked.txt"]);
    assert_eq!(generated(&repo), before);
    let notes: Vec<&str> = run
        .stdout
        .lines()
        .filter(|line| line.contains("pinned version 1.1.0"))
        .collect();
    assert_eq!(notes.len(), 1, "{}", run.output());
    assert!(notes[0].contains("the tool is 1.2.0"), "{}", run.output());

    // Контроль: инструмент версии закрепления те же файлы перепорождает.
    repo.write("tracked.txt", "three\n");
    let control = repo.tool_env(
        &["commit", "-m", SUBJECT, "-m", TRAILER, "--", "tracked.txt"],
        &[("DACC_TEST_TOOL_VERSION", PIN)],
    );
    assert_eq!(control.code, 0, "{}", control.output());
    for path in GENERATED {
        assert!(
            control.stdout.contains(&format!("regenerated: {path}")),
            "{path}: {}",
            control.output()
        );
    }
    assert_ne!(generated(&repo), before);
}

/// `regen_command` проекта — его команда, и запускается как обычно; порождённое DACC она не
/// заменяет.
#[test]
fn the_project_command_still_runs() {
    let repo = pinned_repo("compat-project-command");
    repo.write("dacc.toml", "regen_command = \"sh regen.sh\"\n");
    repo.write("regen.sh", "echo project > site.txt\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "project command"]);
    let before = generated(&repo);
    repo.write("tracked.txt", "two\n");
    let run = newer(
        &repo,
        &["commit", "-m", SUBJECT, "-m", TRAILER, "--", "tracked.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("regenerated: site.txt"),
        "{}",
        run.output()
    );
    assert_in_head(&repo, "site.txt");
    assert_eq!(generated(&repo), before);
}

/// `emit` всех видов без `--check` отказывает новым кодом и советом поднять закрепление и
/// ничего не пишет; `--check` отвечает, что не судит, кодом успеха.
#[test]
fn emit_refuses_to_write_and_check_does_not_judge() {
    let repo = pinned_repo("compat-emit");
    let before = generated(&repo);
    for kind in ["all", "workspace", "rules", "changelog"] {
        let run = newer(&repo, &["emit", kind]);
        assert_eq!(run.code, 1, "emit {kind}: {}", run.output());
        assert!(
            run.verdict().contains(PINNED_CODE),
            "emit {kind}: {}",
            run.output()
        );
        assert!(
            run.stdout.contains("pinned version 1.1.0") && run.stdout.contains("the tool is 1.2.0"),
            "emit {kind}: {}",
            run.output()
        );
        assert!(
            run.stdout.contains("fix: raise the pin"),
            "emit {kind}: {}",
            run.output()
        );
        let check = newer(&repo, &["emit", kind, "--check"]);
        assert_eq!(check.code, 0, "emit {kind} --check: {}", check.output());
        assert!(
            check.stdout.contains("not judged") && check.stdout.contains("pinned version 1.1.0"),
            "emit {kind} --check: {}",
            check.output()
        );
        assert!(!check.stdout.contains("stale"), "{}", check.output());
    }
    assert_eq!(generated(&repo), before);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");

    // Машинный исход: код отказа тот же.
    let json = newer(&repo, &["emit", "all", "--format", "json"]);
    assert_eq!(json.code, 1, "{}", json.output());
    assert!(json.stdout.contains(PINNED_CODE), "{}", json.output());
    let json = newer(&repo, &["emit", "all", "--check", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());

    // Контроль: инструмент версии закрепления порождает.
    let control = repo.tool_env(&["emit", "all"], &[("DACC_TEST_TOOL_VERSION", PIN)]);
    assert_eq!(control.code, 0, "{}", control.output());
    assert_ne!(generated(&repo), before);
}

/// Шаги свежести калитки не запускаются и называют себя незапущенными с причиной; шаг
/// `workspace` и прочие судят снова, когда закрепление поднято.
#[test]
fn the_gate_names_the_freshness_steps_as_not_run() {
    let repo = pinned_repo("compat-gate");
    let run = newer(&repo, &["gate"]);
    assert!(
        !run.output().contains("tool-version-drift"),
        "{}",
        run.output()
    );
    for step in ["directives", "workspace", "rules projections", "changelog"] {
        let line = run
            .stdout
            .lines()
            .find(|line| line.starts_with(&format!("{step}:")))
            .unwrap_or_else(|| panic!("нет строки шага {step}: {}", run.output()));
        assert!(line.contains("pinned version 1.1.0"), "{line}");
        assert!(line.contains("step not run"), "{line}");
    }
    for refusal in [
        "is stale",
        "workspace-stale",
        "rules-stale",
        "directives-stale",
    ] {
        assert!(
            !run.output().contains(refusal),
            "{refusal}: {}",
            run.output()
        );
    }

    // Контроль: под инструментом версии закрепления первый же из них судит.
    let control = repo.tool_env(&["gate"], &[("DACC_TEST_TOOL_VERSION", PIN)]);
    assert!(
        control.output().contains("directives-stale"),
        "{}",
        control.output()
    );
}

/// Шаг правил и `cargo dacc rules` читают прежнюю проекцию как она закоммичена, а не
/// перепорождённую: предел 5 из `dacc.rules`, а не 8 из записи правила.
#[test]
fn the_rules_read_the_projection_of_the_pin() {
    let repo = pinned_repo("compat-rules");
    repo.write("crates/beta/src/big.rs", BIG_FILE);
    let run = newer(&repo, &["rules"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("big.rs"),
        "файл длиннее 5 строк судится по закоммиченной проекции: {}",
        run.output()
    );
    assert!(!run.output().contains("rules-stale"), "{}", run.output());
    assert!(
        !run.output().contains("workspace-stale"),
        "{}",
        run.output()
    );

    // Без длинного файла правила проходят.
    std::fs::remove_file(repo.path("crates/beta/src/big.rs")).expect("файл удалён");
    let clean = newer(&repo, &["rules"]);
    clean.assert_rules_ok();

    // Контроль: под инструментом закрепления устаревшая проекция — отказ, как раньше.
    let control = repo.tool_env(&["rules"], &[("DACC_TEST_TOOL_VERSION", PIN)]);
    assert_eq!(control.code, 1, "{}", control.output());
    assert!(control.output().contains("stale"), "{}", control.output());
}
