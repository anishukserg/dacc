//! Сценарии команды status (работа w-status-command, ADR-2026-064): положение
//! одним вызовом — работы и захваты в полёте, устаревшее, правила, срезы к
//! закрытию и одна следующая команда; ответ укладывается в 2 КБ.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

mod common;
mod work_support;

use common::{Run, TempRepo};
use std::path::PathBuf;
use work_support::{deep, planned_repo, planned_repo_inside};

/// Бюджет ответа status (ADR-2026-064): 2 КБ.
const BUDGET: usize = 2048;

fn status(repo: &TempRepo) -> Run {
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.len() <= BUDGET,
        "ответ {} байт",
        run.stdout.len()
    );
    run
}

fn status_json(repo: &TempRepo) -> Run {
    let run = repo.tool(&["status", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.len() <= BUDGET,
        "ответ {} байт",
        run.stdout.len()
    );
    run
}

/// Правило размера файла: не больше 5 production-строк.
const RULE: &str = "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::FileLines { limit: 5, test_limit: 10 },\n    known: &[],\n);\n";

/// Репозиторий без плана: ни работ, ни порождённых файлов, ни правил.
fn bare_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): база"]);
    repo
}

/// Рабочее пространство из одного члена и записанный снимок в коммите.
fn workspace_repo(name: &str) -> TempRepo {
    let repo = bare_repo(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/alpha/src/lib.rs", "//! Alpha.\n");
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): рабочее пространство"]);
    repo
}

/// Связанная рабочая копия рядом с деревом репозитория.
fn worktree(repo: &TempRepo, name: &str) -> PathBuf {
    let path = repo.beside(name);
    repo.git(&[
        "worktree",
        "add",
        "-q",
        path.to_str().expect("путь в UTF-8"),
        "-b",
        name,
    ]);
    path
}

/// Чистое дерево: последняя строка — `STATUS OK (clean)`, следующая команда —
/// взять работу.
#[test]
fn a_clean_repo_is_clean_and_the_next_step_is_work_next() {
    let repo = planned_repo("status-clean");
    let run = status(&repo);
    assert_eq!(run.verdict(), "STATUS OK (clean)", "{}", run.output());
    assert!(
        run.stdout.contains("next: cargo dacc work next\n"),
        "{}",
        run.output()
    );
}

/// Устаревший снимок рабочего пространства назван с командой исправления и
/// выбран следующим шагом.
#[test]
fn a_stale_workspace_snapshot_is_listed_with_its_fix_and_chosen_as_next() {
    let repo = workspace_repo("status-stale-workspace");
    let fresh = status(&repo);
    assert_eq!(fresh.verdict(), "STATUS OK (clean)", "{}", fresh.output());

    repo.write(
        "crates/beta/Cargo.toml",
        "[package]\nname = \"beta\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/beta/src/lib.rs", "//! Beta.\n");
    let run = status(&repo);
    assert!(
        run.stdout
            .contains("doc/workspace.tsv is stale: cargo dacc emit workspace"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("next: cargo dacc emit workspace\n"),
        "{}",
        run.output()
    );
    assert_eq!(run.verdict(), "STATUS OK (1 items)", "{}", run.output());
}

/// Устаревший AGENTS.md назван с командой исправления.
#[test]
fn stale_agent_directives_are_listed_with_their_fix() {
    let repo = bare_repo("status-stale-agents");
    repo.write("AGENTS.md", "# от руки\n");
    let run = status(&repo);
    assert!(
        run.stdout
            .contains("AGENTS.md is stale: cargo dacc emit all"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("next: cargo dacc emit all\n"),
        "{}",
        run.output()
    );
}

/// Нарушение правил члена считается: число нарушений по члену и выдержка.
#[test]
fn rule_violations_are_counted_per_member() {
    let repo = workspace_repo("status-rules");
    repo.write("doc/rule/r-file-size.rs", RULE);
    repo.write(
        "crates/alpha/src/lib.rs",
        "//! Alpha.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n",
    );
    repo.write(
        "crates/alpha/src/big.rs",
        "//! Alpha.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\n",
    );
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let run = status(&repo);
    assert!(
        run.stdout.contains("alpha: 1 violation"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("r-file-size"), "{}", run.output());
    assert_eq!(run.verdict(), "STATUS OK (1 items)", "{}", run.output());
}

/// Член с записью компонента `Macro` без вызова `check_crate!(` — нарушение
/// шага калитки `rules`: status называет его так же, а следующий шаг — калитка,
/// которая выводит полный перечень.
#[test]
fn a_missing_check_crate_call_is_a_violation_like_in_the_gate() {
    let repo = workspace_repo("status-presence");
    repo.write("doc/rule/r-file-size.rs", RULE);
    repo.write(
        "doc/component/c-alpha.rs",
        "dacc_work::component!(\"c-alpha\",\n    member: crate::workspace::alpha,\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: RulesEntry::Macro,\n);\n",
    );
    assert_eq!(repo.tool(&["emit", "rules"]).code, 0);
    let run = status(&repo);
    assert!(
        run.stdout.contains("alpha: 1 violation"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("check_crate!() is missing"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("next: cargo dacc gate\n"),
        "{}",
        run.output()
    );

    // Освобождение компонента снимает нарушение.
    repo.write(
        "doc/component/c-alpha.rs",
        "dacc_work::component!(\"c-alpha\",\n    member: crate::workspace::alpha,\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: RulesEntry::Exempt {\n        reason: NonEmptyStr::new(\"not wired yet\"),\n    },\n);\n",
    );
    let exempt = status(&repo);
    assert!(exempt.stdout.contains("rules: ok"), "{}", exempt.output());
}

/// Работа в полёте названа с командой приземления, которая и есть следующий шаг.
#[test]
fn a_work_in_flight_is_listed_and_its_land_command_is_next() {
    let repo = planned_repo("status-flight");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    let run = status(&repo);
    assert!(
        run.stdout.contains("w-001") && run.stdout.contains("cargo dacc work land w-001"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("next: cargo dacc work land w-001\n"),
        "{}",
        run.output()
    );
    assert_eq!(run.verdict(), "STATUS OK (1 items)", "{}", run.output());
}

/// Захват другой копии назван вместе с копией-владельцем.
#[test]
fn a_claim_of_another_worktree_names_its_owner() {
    let repo = planned_repo("status-claim");
    let tree = worktree(&repo, "wt-status");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);

    let run = repo.tool_in(&tree, &["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("w-001 claimed by ")
            && run
                .stdout
                .contains(&repo.root.to_string_lossy().into_owned()),
        "{}",
        run.output()
    );
    // Чужая работа не приземляется отсюда: следующий шаг — взять другую.
    assert!(
        run.stdout.contains("next: cargo dacc work next\n"),
        "{}",
        run.output()
    );
}

/// Владелец захвата — путь его дерева, и строка захвата не обрезается: корень
/// длиннее строки ответа назван целиком и в тексте, и в JSON.
#[test]
fn a_claim_names_its_owner_when_the_root_is_longer_than_a_line() {
    let repo = planned_repo_inside("status-claim-long", &deep(4));
    let owner = repo.root.to_string_lossy().into_owned();
    assert!(owner.chars().count() > 160, "корень короче строки: {owner}");
    let tree = worktree(&repo, "wt-status-long");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);

    let text = repo.tool_in(&tree, &["status"]);
    let json = repo.tool_in(&tree, &["status", "--format", "json"]);
    assert!(
        text.stdout
            .contains(&format!("  w-001 claimed by {owner}\n")),
        "{}",
        text.output()
    );
    assert!(
        json.stdout.contains(&format!("\"who\": \"{owner}\"")),
        "{}",
        json.output()
    );
    for run in [&text, &json] {
        assert_eq!(run.code, 0, "{}", run.output());
        assert!(
            run.stdout.len() <= BUDGET,
            "ответ {} байт",
            run.stdout.len()
        );
    }
}

/// Предел ответа держит бюджет, а не обрезка строки: корень длиннее бюджета не
/// раздувает ответ (захват уходит в «and N more»); корень около 2900 знаков,
/// короче PATH_MAX.
#[test]
fn a_claim_with_a_root_beyond_the_budget_does_not_widen_the_answer() {
    let repo = planned_repo_inside("status-claim-huge", &deep(50));
    let tree = worktree(&repo, "wt-status-huge");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    for args in [&["status"][..], &["status", "--format", "json"]] {
        let run = repo.tool_in(&tree, args);
        assert_eq!(run.code, 0, "{}", run.output());
        assert!(
            run.stdout.len() <= BUDGET,
            "ответ {} байт",
            run.stdout.len()
        );
        // Захват посчитан, хотя в ответ не вошёл.
        assert!(
            run.stdout.contains("1 items") || run.stdout.contains("\"items\": 1"),
            "{}",
            run.output()
        );
    }
}

/// Грязный журнал назван с командой исправления и выбирается раньше работы
/// в полёте.
#[test]
fn a_dirty_journal_is_listed_before_the_work_in_flight() {
    let repo = planned_repo("status-dirty");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    let journal = repo.path("doc/journal.toml");
    let mut text = std::fs::read_to_string(&journal).expect("журнал записан");
    text.push('\n');
    std::fs::write(&journal, text).expect("журнал изменён");

    let run = status(&repo);
    assert!(
        run.stdout
            .contains("doc/journal.toml has uncommitted changes: git checkout -- doc/journal.toml"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("next: git checkout -- doc/journal.toml\n"),
        "{}",
        run.output()
    );
}

/// Срез, все работы которого завершены, предложен к закрытию; срез с
/// незавершённой работой — нет.
#[test]
fn a_slice_with_all_works_finished_is_ready_to_close() {
    let repo = planned_repo("status-slice");
    repo.write(
        "doc/slice/s-002.rs",
        "dacc_work::slice!(2,\n    title: NonEmptyStr::new(\"Второй срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    repo.write(
        "doc/work/w-003.rs",
        "dacc_work::work!(3,\n    title: NonEmptyStr::new(\"Третья работа\"),\n    slice: crate::slice::s-002,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.commit_work("[CHORE](cli): второй срез", "w-001");
    for work in ["w-001", "w-002"] {
        let run = repo.tool(&["work", "drop", work, "--reason", "снята"]);
        assert_eq!(run.code, 0, "{}", run.output());
    }

    let run = status(&repo);
    assert!(
        run.stdout.contains("s-001") && run.stdout.contains("cargo dacc slice close s-001"),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout.contains("slice close s-002"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("next: cargo dacc slice close s-001\n"),
        "{}",
        run.output()
    );
}

/// Срез, все работы которого завершены, но контракт не исполняется, назван
/// незакрываемым с причиной; команда закрытия не предлагается.
#[test]
fn a_slice_whose_contract_fails_is_not_closable_and_not_recommended() {
    let repo = planned_repo("status-not-closable");
    std::fs::remove_file(repo.path("doc/invariant/i-001.rs")).expect("инвариант есть");
    repo.commit_work("[CHORE](cli): без инварианта", "w-001");
    for work in ["w-001", "w-002"] {
        let run = repo.tool(&["work", "drop", work, "--reason", "снята"]);
        assert_eq!(run.code, 0, "{}", run.output());
    }
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());

    let run = status(&repo);
    assert!(
        run.stdout.contains("s-001 not closable: "),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("slice close"), "{}", run.output());
    assert!(
        run.stdout.contains("next: cargo dacc work next\n"),
        "{}",
        run.output()
    );
    let json = status_json(&repo);
    assert!(
        json.stdout.contains("\"state\": \"not closable\""),
        "{}",
        json.output()
    );
}

/// Машинный ответ повторяет разделы текстового и несёт `next`.
#[test]
fn json_carries_the_same_sections_and_the_next_command() {
    let repo = planned_repo("status-json");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    let run = status_json(&repo);
    let json = run.stdout.trim();
    assert!(json.starts_with('{') && json.ends_with('}'), "{json}");
    for key in [
        "\"schema\": \"dacc-status\"",
        "\"in_flight\": [",
        "\"stale\": [",
        "\"rules\": {",
        "\"slices_ready\": [",
        "\"more\": {",
    ] {
        assert!(json.contains(key), "нет {key}: {json}");
    }
    assert!(json.contains("\"id\": \"w-001\""), "{json}");
    assert!(
        json.contains("\"next\": \"cargo dacc work land w-001\""),
        "{json}"
    );
    assert!(
        json.contains("\"verdict\": \"STATUS OK (1 items)\""),
        "{json}"
    );

    let clean = status_json(&planned_repo("status-json-clean"));
    assert!(
        clean.stdout.contains("\"next\": \"cargo dacc work next\""),
        "{}",
        clean.output()
    );
    assert!(
        clean.stdout.contains("\"verdict\": \"STATUS OK (clean)\""),
        "{}",
        clean.output()
    );
}

/// Много срезов к закрытию не раздувают ответ: список усечён явной строкой
/// «and N more», итог укладывается в 2 КБ в обоих форматах.
#[test]
fn a_long_list_is_truncated_explicitly_within_the_budget() {
    let repo = planned_repo("status-budget");
    for n in 100..130 {
        repo.write(
            &format!("doc/slice/s-{n}.rs"),
            &format!("dacc_work::slice!({n},\n    title: NonEmptyStr::new(\"Срез {n}\"),\n    specification: crate::rfc::rfc_001,\n);\n"),
        );
        repo.write(
            &format!("doc/work/w-{n}.rs"),
            &format!("dacc_work::work!({n},\n    title: NonEmptyStr::new(\"Работа {n}\"),\n    slice: crate::slice::s-{n},\n    taxon: taxon!(Subsystem, Cli),\n);\n"),
        );
    }
    repo.commit_work("[CHORE](cli): много срезов", "w-001");
    for n in 100..130 {
        let run = repo.tool(&["work", "drop", &format!("w-{n}"), "--reason", "снята"]);
        assert_eq!(run.code, 0, "{}", run.output());
    }

    let text = status(&repo);
    assert!(text.stdout.contains(" more\n"), "{}", text.output());
    assert!(
        text.verdict().starts_with("STATUS OK ("),
        "{}",
        text.output()
    );
    let json = status_json(&repo);
    assert!(
        json.stdout.contains("\"slices_ready\": ["),
        "{}",
        json.output()
    );
    assert!(
        !json.stdout.contains("\"slices_ready\": 0}"),
        "усечение не названо: {}",
        json.output()
    );
}

/// Неизвестный аргумент — отказ с использованием, а не молчание.
#[test]
fn an_unknown_argument_is_refused() {
    let repo = planned_repo("status-usage");
    let run = repo.tool(&["status", "--bogus"]);
    assert_eq!(run.code, 2, "{}", run.output());
}
