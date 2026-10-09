//! RedBefore исполняется (работа w-red-before-runs): названный тест наложен на
//! дерево родителя без починки и обязан не пройти там; тест, зелёный и до
//! починки, ничего не доказывает, и приземление отвергается.

mod common;

use common::{Run, TempRepo};
use std::time::Instant;

/// Библиотека до починки: значение единица.
const LIB_BEFORE: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    1\n}\n";

/// Библиотека после починки: значение двойка.
const LIB_AFTER: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    2\n}\n";

/// Репозиторий с таксономией, срезом, работой-дефектом w-003 и, если
/// `with_crate`, крейтом `probe` в базовом коммите: родитель починки собирается
/// и запускает тесты.
fn defect_repo(name: &str, with_crate: bool) -> TempRepo {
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
    repo.write("doc/journal/README.md", "журнал\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    if with_crate {
        for (path, text) in common::minimal_crate_files() {
            repo.write(path, text);
        }
        repo.write("src/lib.rs", LIB_BEFORE);
    }
    repo.commit_work("[CHORE](cli): база", "w-001");
    repo.set_executor("a-maintainer");
    repo
}

fn land(repo: &TempRepo, test: &str) -> Run {
    repo.tool(&["work", "land", "w-003", "--red-before", test])
}

fn assert_refused(run: &Run, code: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.verdict().contains(code), "{}", run.output());
}

/// Тест, зелёный и до починки, не доказывает отказ: приземление отвергается
/// кодом red-before-green, событие не пишется. Замер: цена запуска до отказа.
#[test]
fn a_test_green_before_the_fix_is_refused() {
    let repo = defect_repo("red-before-green", true);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn value_is_positive() {\n    assert!(probe::value() > 0);\n}\n",
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.commit_work("[FIX](cli): починка с зелёным тестом", "w-003");

    let started = Instant::now();
    let run = land(&repo, "value_is_positive");
    eprintln!("red-before run: {:.2}s", started.elapsed().as_secs_f64());
    assert_refused(&run, "red-before-green");
    assert!(
        run.verdict().contains("value_is_positive"),
        "{}",
        run.output()
    );
    let state = repo.tool(&["work", "state", "w-003"]).stdout;
    assert!(state.contains("planned"), "{state}");
}

/// Тест, падающий на родителе, — настоящий RedBefore: тестовый файл коммита
/// наложен на дерево родителя, тест падает, на дереве коммита проходит.
#[test]
fn a_test_red_on_the_parent_lands() {
    let repo = defect_repo("red-before-red", true);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn value_is_two() {\n    assert_eq!(probe::value(), 2);\n}\n",
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.commit_work("[FIX](cli): значение двойка", "w-003");

    let run = land(&repo, "probe::value_is_two");
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    assert!(
        journal.contains("red_before = \"probe::value_is_two\""),
        "{journal}"
    );
}

/// Починка в тестовой опоре (работа w-red-before-support): вспомогательный
/// модуль без тестов на родителя не накладывается — иначе вместе с тестом
/// приехала бы и сама починка, и честно красный тест стал бы зелёным.
#[test]
fn a_fix_in_test_support_lands_with_a_red_test() {
    let repo = defect_repo("red-before-support", true);
    repo.write(
        "tests/support/mod.rs",
        "/// Удвоение.\npub fn doubled(x: u32) -> u32 {\n    x\n}\n",
    );
    repo.commit_work("[CHORE](cli): опора тестов", "w-001");
    repo.write(
        "tests/support/mod.rs",
        "/// Удвоение.\npub fn doubled(x: u32) -> u32 {\n    x * 2\n}\n",
    );
    repo.write(
        "tests/probe.rs",
        "mod support;\n\n#[test]\nfn doubled_value_is_two() {\n    assert_eq!(support::doubled(probe::value()), 2);\n}\n",
    );
    repo.commit_work("[FIX](cli): удвоение в опоре", "w-003");

    let run = land(&repo, "probe::doubled_value_is_two");
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Тест, не собирающийся на родителе (там нет починённого API), тоже красный.
#[test]
fn a_test_that_does_not_compile_on_the_parent_lands() {
    let repo = defect_repo("red-before-compile", true);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn api_exists() {\n    assert_eq!(probe::added(), 3);\n}\n",
    );
    repo.write(
        "src/lib.rs",
        &format!("{LIB_BEFORE}\n/// Новый API.\npub fn added() -> u32 {{\n    3\n}}\n"),
    );
    repo.commit_work("[FIX](cli): новый API", "w-003");
    let run = land(&repo, "api_exists");
    assert_eq!(run.code, 0, "{}", run.output());
}

/// `#[cfg(test)]` без `#[test]` — не тест; `#[cfg(not(test))]` над тестом
/// выключает его из сборки тестов; тест внутри исходника не наложить на родителя.
#[test]
fn only_a_real_test_in_a_test_file_proves_anything() {
    let repo = defect_repo("red-before-attribute", true);
    repo.write(
        "tests/probe.rs",
        "#[cfg(test)]\nfn only_cfg() {\n    panic!();\n}\n\n#[test]\n#[cfg(not(test))]\nfn never_built() {\n    panic!();\n}\n",
    );
    repo.write(
        "src/lib.rs",
        &format!(
            "{LIB_AFTER}\n#[cfg(test)]\nmod unit {{\n    #[test]\n    fn inside_source() {{\n        assert_eq!(super::value(), 2);\n    }}\n}}\n"
        ),
    );
    repo.commit_work("[FIX](cli): тесты разного вида", "w-003");

    assert_refused(&land(&repo, "only_cfg"), "red-before-unknown");
    assert_refused(&land(&repo, "never_built"), "red-before-unknown");
    let run = land(&repo, "inside_source");
    assert_refused(&run, "red-before-not-test-file");
    assert!(run.verdict().contains("src/lib.rs"), "{}", run.output());
}

/// Родитель без манифеста не отличает красный тест от сломанного дерева:
/// запуск невозможен, код red-before-not-run.
#[test]
fn a_parent_without_a_manifest_cannot_run_the_test() {
    let repo = defect_repo("red-before-no-manifest", false);
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn probe_was_red() {\n    panic!();\n}\n",
    );
    repo.commit_work("[FIX](cli): тест без крейта в родителе", "w-003");
    assert_refused(&land(&repo, "probe_was_red"), "red-before-not-run");
}
