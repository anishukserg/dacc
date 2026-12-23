//! Ярус тестов коммита (ADR-2026-084, работа w-test-tiers): ключ `commit_test_profile`
//! в `dacc.toml` называет профиль nextest, и калитка коммита гоняет его тесты — слова
//! `--profile <имя>` без `--ignore-default-filter`; `--full`, ярус записей и дерево
//! без ключа гоняют все тесты. Вердикт яруса с ключом называет то, что профиль не запустил.
//! Слова без ключа закреплены в `gate_nextest_tool`.

use crate::common;

use common::gate_probe::{gate_nextest_words, json_verdict, refused_at_the_test_step};
use common::tier::{tiered_workspace, FAILING_TEST};

/// Охват и десять флагов шага, как их закрепило решение 74.
const PINNED: [&str; 11] = [
    "--workspace",
    "--all-targets",
    "--no-fail-fast",
    "--locked",
    "--cargo-message-format=json",
    "--no-tests=pass",
    "--retries=0",
    "--ignore-default-filter",
    "--status-level=fail",
    "--failure-output=immediate",
    "--success-output=never",
];

#[test]
fn the_commit_tier_with_the_key_runs_the_profile_without_ignoring_its_filter() {
    let words = gate_nextest_words(
        "tier-profile-commit",
        "commit_test_profile = \"fast\"\n",
        &["gate"],
    );
    // Охват и восемь флагов — как есть, в прежнем порядке, затем профиль.
    let kept = PINNED
        .into_iter()
        .filter(|w| *w != "--ignore-default-filter");
    let expected: Vec<String> = kept
        .chain(["--profile", "fast"])
        .map(str::to_owned)
        .collect();
    assert_eq!(words, expected);
}

#[test]
fn the_full_gate_with_the_key_keeps_the_pinned_words() {
    let words = gate_nextest_words(
        "tier-profile-full",
        "commit_test_profile = \"fast\"\n",
        &["gate", "--full"],
    );
    assert_eq!(words, PINNED);
}

#[test]
fn the_tree_without_the_key_keeps_the_pinned_words() {
    let words = gate_nextest_words("tier-profile-none", "doctest_floor = \"0\"\n", &["gate"]);
    assert_eq!(words, PINNED);
}

#[test]
fn the_commit_tier_runs_only_the_profile_and_the_verdict_counts_the_tests_left_out() {
    let repo = tiered_workspace("tier-profile-verdict", true);
    let prose = repo.tool(&["gate", "--commit-tier"]);
    assert_eq!(prose.code, 0, "{}", prose.output());
    assert!(
        prose
            .verdict()
            .contains("; tests: profile fast, skipped tests 1, binaries 1"),
        "{}",
        prose.verdict()
    );
    let structured = repo.tool(&["gate", "--commit-tier", "--format", "json"]);
    let verdict = json_verdict(&structured);
    assert_eq!(verdict.get("tests_profile").text(), "fast");
    assert_eq!(verdict.get("tests_skipped").number(), Some(1));
    assert_eq!(verdict.get("binaries_skipped").number(), Some(1));
}

#[test]
fn without_the_key_the_same_tree_runs_every_test_and_the_failing_one_refuses() {
    let repo = tiered_workspace("tier-profile-control", false);
    let run = repo.tool(&["gate", "--commit-tier"]);
    refused_at_the_test_step(&run);
}

#[test]
fn the_records_tier_with_the_key_runs_every_test() {
    let repo = tiered_workspace("tier-profile-records", true);
    // Падающий тест реестра, который ярус записей судит; профиль fast его бы исключил.
    repo.write("doc/tests/boom.rs", FAILING_TEST);
    repo.write(
        ".config/nextest.toml",
        "[profile.fast]\ndefault-filter = 'not binary_id(=reg::boom)'\n",
    );
    let run = repo.tool(&["gate", "--records-tier"]);
    refused_at_the_test_step(&run);
}
