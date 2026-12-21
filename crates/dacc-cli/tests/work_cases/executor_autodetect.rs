//! Исполнитель задаётся один раз, RedBefore находится сам (работа
//! w-executor-config, ADR-2026-063): профиль берётся из `DACC_EXECUTOR`, затем
//! из `git config dacc.executor`; `work land` дефекта без `--red-before` ищет
//! тесты, добавленные или изменённые коммитом, и доказательством делает те, что
//! падают на родителе.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};

/// Библиотека до починки: значение единица.
const LIB_BEFORE: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    1\n}\n";

/// Библиотека после починки: значение двойка.
const LIB_AFTER: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    2\n}\n";

/// Репозиторий с работой-дефектом w-003 и крейтом `probe` в базовом коммите.
/// Профиль не задан ни окружением, ни настройкой git.
fn defect_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.write(
        "doc/work/w-003.rs",
        "dacc_work::work!(\"w-003\",\n    title: NonEmptyStr::new(\"Починка расхождения\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_001, limitation: crate::limitation::l_001 },\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n",
    );
    repo.write(
        "doc/admission/a-maintainer.rs",
        "dacc_work::admission!(\"a-maintainer\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"сопровождающий\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.write(
        "doc/admission/a-limited.rs",
        "dacc_work::admission!(\"a-limited\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"человек\") },\n    rights: Rights { authorship: true, landing: false, irreversible: false },\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", LIB_BEFORE);
    repo.commit_work("[CHORE](cli): база", "w-001");
    repo
}

/// Репозиторий с настройкой исполнителя в git и починкой, чей тест красный на
/// родителе: `tests/probe.rs::value_is_two`.
fn fixed_repo(name: &str) -> TempRepo {
    let repo = defect_repo(name);
    repo.git(&["config", "dacc.executor", "a-maintainer"]);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn value_is_two() {\n    assert_eq!(probe::value(), 2);\n}\n",
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.commit_work("[FIX](cli): значение двойка", "w-003");
    repo
}

fn land(repo: &TempRepo) -> Run {
    repo.tool(&["work", "land", "w-003"])
}

fn journal(repo: &TempRepo) -> String {
    repo.git(&["show", "HEAD:doc/journal.toml"])
}

/// Профиль из `git config dacc.executor` заменяет переменную окружения.
#[test]
fn git_config_names_the_executor() {
    let repo = fixed_repo("executor-git-config");
    let run = repo.tool(&[
        "work",
        "land",
        "w-003",
        "--red-before",
        "probe::value_is_two",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    assert!(journal(&repo).contains("landed"), "{}", journal(&repo));
}

/// Переменная окружения перекрывает настройку git: профиль без права landing
/// из окружения отказывает, хотя настройка называет профиль с правом.
#[test]
fn the_environment_overrides_git_config() {
    let repo = fixed_repo("executor-env-wins");
    let run = repo.tool_env(
        &[
            "work",
            "land",
            "w-003",
            "--red-before",
            "probe::value_is_two",
        ],
        &[("DACC_EXECUTOR", "a-limited")],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("landing-denied"), "{}", run.output());
    assert!(run.stdout.contains("a-limited"), "{}", run.output());
}

/// Ни окружения, ни настройки: отказ с исправлением `git config dacc.executor`.
#[test]
fn no_executor_anywhere_is_refused_with_the_fix() {
    let repo = fixed_repo("executor-none");
    repo.git(&["config", "--unset", "dacc.executor"]);
    let run = land(&repo);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("landing-denied"), "{}", run.output());
    assert!(
        run.stdout.contains("git config dacc.executor <profile>"),
        "{}",
        run.output()
    );
}

/// Без --red-before приземление находит тест, добавленный коммитом и красный
/// на родителе, и записывает его как доказательство.
#[test]
fn red_before_is_detected_when_not_named() {
    let repo = fixed_repo("autodetect-red");
    let run = land(&repo);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    assert!(
        journal(&repo).contains("red_before = \"probe::value_is_two\""),
        "{}",
        journal(&repo)
    );
}

/// Ни один добавленный или изменённый тест не падает на родителе: отказ
/// red-before-none-found, исправление называет --red-before.
#[test]
fn no_red_test_is_refused_naming_the_flag() {
    let repo = defect_repo("autodetect-none");
    repo.git(&["config", "dacc.executor", "a-maintainer"]);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn value_is_positive() {\n    assert!(probe::value() > 0);\n}\n",
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.commit_work("[FIX](cli): починка с зелёным тестом", "w-003");
    let run = land(&repo);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("red-before-none-found"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("--red-before"), "{}", run.output());
    assert!(
        repo.tool(&["work", "state", "w-003"])
            .stdout
            .contains("planned"),
        "работа не приземлена"
    );
}

/// Изменённый тест, чьё тело поменялось, — кандидат; нетронутый тот же файла —
/// нет. Красные находятся одним прогоном, в журнал идёт первый, остальные
/// названы в выводе.
#[test]
fn changed_tests_are_candidates_and_all_reds_are_named() {
    let repo = defect_repo("autodetect-changed");
    repo.git(&["config", "dacc.executor", "a-maintainer"]);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn value_is_positive() {\n    assert!(probe::value() > 0);\n}\n\n#[test]\nfn value_is_small() {\n    assert!(probe::value() < 5);\n}\n",
    );
    repo.commit_work("[CHORE](cli): тесты значения", "w-001");
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn value_is_positive() {\n    assert!(probe::value() > 0);\n}\n\n#[test]\nfn value_is_small() {\n    assert!(probe::value() < 5);\n    assert_eq!(probe::value(), 2);\n}\n\n#[test]\nfn value_is_even() {\n    assert_eq!(probe::value() % 2, 0);\n}\n",
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.commit_work("[FIX](cli): значение двойка", "w-003");
    let run = land(&repo);
    assert_eq!(run.code, 0, "{}", run.output());
    let text = journal(&repo);
    assert!(
        text.contains("red_before = \"probe::value_is_small\""),
        "{text}"
    );
    assert!(
        !text.contains("value_is_positive"),
        "нетронутый тест не кандидат: {text}"
    );
    assert!(
        run.stdout.contains("probe::value_is_even"),
        "{}",
        run.output()
    );
}

/// Явный --red-before автопоиск пропускает: в журнале ровно названный тест.
#[test]
fn an_explicit_red_before_skips_detection() {
    let repo = defect_repo("autodetect-explicit");
    repo.git(&["config", "dacc.executor", "a-maintainer"]);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn value_is_two() {\n    assert_eq!(probe::value(), 2);\n}\n\n#[test]\nfn value_is_even() {\n    assert_eq!(probe::value() % 2, 0);\n}\n",
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.commit_work("[FIX](cli): значение двойка", "w-003");
    let run = repo.tool(&[
        "work",
        "land",
        "w-003",
        "--red-before",
        "probe::value_is_even",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
    let text = journal(&repo);
    assert!(
        text.contains("red_before = \"probe::value_is_even\""),
        "{text}"
    );
    assert!(!text.contains("value_is_two"), "{text}");
}
