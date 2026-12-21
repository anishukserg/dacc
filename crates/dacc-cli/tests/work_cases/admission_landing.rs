//! Приземление сверяется с правом `landing` профиля (работа
//! w-landing-right-enforced): `cargo dacc work land` не приземляет работу без
//! профиля или без права landing, и отказ называет профиль. Сценарии идут
//! одним тестом: DACC_EXECUTOR — переменная процесса, и параллельные сценарии
//! с разными профилями перемешались бы.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::TempRepo;

/// Репозиторий с таксономией, срезом, работой без радиуса и двумя профилями
/// допуска: без права landing и с ним. База коммитится с трейлером Dacc-Work.
fn landing_repo(name: &str) -> TempRepo {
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
        "doc/admission/a-limited.rs",
        "dacc_work::admission!(\"a-limited\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"человек\") },\n    rights: Rights { authorship: true, landing: false, irreversible: false },\n);\n",
    );
    repo.write(
        "doc/admission/a-full.rs",
        "dacc_work::admission!(\"a-full\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"сопровождающий\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-001",
    ]);
    // Корневой коммит не приземляется: права читаются по дереву родителя.
    repo.write(
        "doc/journal/README.md",
        "журнал\n\nЖурнал ведёт инструмент.\n",
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
    repo
}

/// Приземление требует право landing: без профиля и без права — отказ
/// landing-denied, с правом — отказ уходит дальше, к полному ярусу калитки.
#[test]
fn land_requires_the_landing_right() {
    let repo = landing_repo("landing-right");

    // Незаявленный профиль приземлять не может.
    let undeclared = repo.tool(&["work", "land", "w-001"]);
    assert_eq!(undeclared.code, 1, "{}", undeclared.output());
    assert!(
        undeclared.stdout.contains("landing-denied"),
        "{}",
        undeclared.output()
    );
    assert!(
        undeclared.stdout.contains("no executor profile declared"),
        "{}",
        undeclared.output()
    );

    // Профиль без права landing не приземляет: отказ называет профиль.
    let refused = repo.tool_env(
        &["work", "land", "w-001"],
        &[("DACC_EXECUTOR", "a-limited")],
    );
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.stdout.contains("landing-denied"),
        "{}",
        refused.output()
    );
    assert!(refused.stdout.contains("a-limited"), "{}", refused.output());

    // Контроль: профиль с правом проходит проверку допуска — отказ уже не про
    // приземление, а про полный ярус калитки (крейта нет).
    let allowed = repo.tool_env(&["work", "land", "w-001"], &[("DACC_EXECUTOR", "a-full")]);
    assert_eq!(allowed.code, 1, "{}", allowed.output());
    assert!(
        !allowed.stdout.contains("landing-denied"),
        "{}",
        allowed.output()
    );
    assert!(
        allowed.stdout.contains("full gate tier"),
        "{}",
        allowed.output()
    );
}
