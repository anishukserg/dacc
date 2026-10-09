//! Сценарии доказательств приземления работы (решение 15): дефект и необратимое
//! изменение приземляются только с RedBefore, и тест обязан падать до починки.

mod common;
mod work_support;

use work_support::*;

/// Анти-вакуум (работа w-evidence-land): приземление дефекта — работа с
/// происхождением Divergence — без вида доказательства RedBefore отвергается с
/// кодом причины, а с --red-before событие landed несёт предмет вида.
#[test]
fn land_demands_red_before_for_a_defect_fix() {
    let repo = planned_repo("work-red-before");
    repo.write(
        "doc/work/w-003.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Починка расхождения\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc-001, limitation: crate::limitation::l-001 },\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    minimal_crate(&repo);
    repo.commit_work("[CHORE](cli): база с крейтом", "w-001");
    fix_commit(
        &repo,
        "[FIX](cli): расхождение закрыто",
        "#[test]\nfn refused_before_the_fix() {\n    assert!(probe::fixed());\n}\n",
    );

    // Без RedBefore приземление дефекта отвергается до калитки.
    let run = repo.tool(&["work", "land", "w-003"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.verdict().contains("--red-before"), "{}", run.output());

    // Вид с предметом приземляется, и событие landed несёт предмет.
    let run = repo.tool(&[
        "work",
        "land",
        "w-003",
        "--red-before",
        "refused_before_the_fix",
    ]);
    assert_ok(&run);
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    assert!(
        journal.contains("red_before = \"refused_before_the_fix\""),
        "{journal}"
    );
}

/// RedBefore называет существующий тест дерева (работа w-red-before-exists):
/// вымышленное имя отвергается, настоящее приземляет работу.
#[test]
fn red_before_names_a_test_that_exists() {
    let repo = planned_repo("work-red-before-exists");
    repo.write(
        "doc/work/w-003.rs",
        "dacc_work::work!(\"w-003\",\n    title: NonEmptyStr::new(\"Починка расхождения\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_001, limitation: crate::limitation::l_001 },\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n",
    );
    minimal_crate(&repo);
    repo.commit_work("[CHORE](cli): база с крейтом", "w-001");
    fix_commit(
        &repo,
        "[FIX](cli): починка с тестом",
        "#[test]\nfn probe_was_red() {\n    assert!(probe::fixed());\n}\n",
    );

    // Вымышленное имя — отказ: доказательство называет тест дерева.
    let refused = repo.tool(&[
        "work",
        "land",
        "w-003",
        "--red-before",
        "net_takogo_testa_vovse",
    ]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(refused.verdict().contains("test"), "{}", refused.output());

    // Настоящее имя теста дерева приземляет работу.
    assert_ok(&repo.tool(&["work", "land", "w-003", "--red-before", "probe_was_red"]));
}

/// RedBefore доказывает тест, а не имя функции (работа w-red-before-test):
/// имя совпадает точно, и на функции стоит атрибут теста — обычная функция и
/// префикс имени отказываются кодом red-before-unknown.
#[test]
fn red_before_proves_a_test_not_a_function_name() {
    let repo = planned_repo("work-red-before-attribute");
    repo.write(
        "doc/work/w-003.rs",
        "dacc_work::work!(\"w-003\",\n    title: NonEmptyStr::new(\"Починка расхождения\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_001, limitation: crate::limitation::l_001 },\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n",
    );
    // Обычная функция без атрибута теста и тест с именем-продолжением.
    repo.write(
        "tests/probe.rs",
        "#[allow(dead_code)]\nfn probe_was_red() {}\n\n#[test]\nfn probe_was_red_helper() {}\n",
    );
    minimal_crate(&repo);
    repo.commit_work("[FIX](cli): починка с функцией", "w-003");

    // Обычная функция — не тест: имя есть, атрибута нет.
    let refused = repo.tool(&["work", "land", "w-003", "--red-before", "probe_was_red"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("red-before-unknown"),
        "{}",
        refused.output()
    );

    // Префикс имени не принимается за имя теста.
    let refused = repo.tool(&["work", "land", "w-003", "--red-before", "probe_was_re"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("red-before-unknown"),
        "{}",
        refused.output()
    );

    // Тест с атрибутом и точным именем приземляет работу.
    // Родитель собирается, а тест падает на нём: помощник проходит и там.
    fix_commit(
        &repo,
        "[FIX](cli): тест на месте",
        "#[test]\nfn probe_was_red() {\n    assert!(probe::fixed());\n}\n\n#[test]\nfn probe_was_red_helper() {}\n",
    );
    assert_ok(&repo.tool(&["work", "land", "w-003", "--red-before", "probe_was_red"]));
}
