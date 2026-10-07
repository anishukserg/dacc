//! Выдача работы сверяется с допуском профиля (гипотеза H3, решение 52):
//! `cargo dacc work next` не выдаёт работу, радиус которой требует права,
//! отсутствующего у объявленного профиля исполнителя, и отказ называет
//! профиль и требуемое право. Порог H3 — ноль выдач выше допуска.

mod common;

use common::TempRepo;

/// Репозиторий с работой постоянного радиуса и двумя профилями допуска:
/// без права необратимого исполнения и с ним.
fn handout_repo(name: &str) -> TempRepo {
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
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Persistent,\n);\n",
    );
    repo.write(
        "doc/admission/a-limited.rs",
        "dacc_work::admission!(\"a-limited\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"человек\") },\n    rights: Rights { authorship: true, landing: true, irreversible: false },\n);\n",
    );
    repo.write(
        "doc/admission/a-full.rs",
        "dacc_work::admission!(\"a-full\",\n    identity: Identity::Agent { name: NonEmptyStr::new(\"зутест\"), model: NonEmptyStr::new(\"модель\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): база"]);
    repo
}

/// Сценарии допуска идут одним тестом: DACC_EXECUTOR — переменная процесса,
/// и параллельные сценарии с разными профилями перемешались бы.
#[test]
fn a_work_above_the_admission_is_not_handed_out() {
    let repo = handout_repo("handout");

    // Незаявленный профиль допуска не получает — допуск не берётся
    // пожеланием.
    std::env::remove_var("DACC_EXECUTOR");
    let undeclared = repo.tool(&["work", "next"]);
    assert_eq!(undeclared.code, 1, "{}", undeclared.output());
    assert!(
        undeclared.stdout.contains("admission-denied"),
        "{}",
        undeclared.output()
    );
    assert!(
        undeclared.stdout.contains("no executor profile declared"),
        "{}",
        undeclared.output()
    );

    // Права необратимого исполнения нет: отказ называет профиль и
    // требуемое право.
    std::env::set_var("DACC_EXECUTOR", "a-limited");
    let refused = repo.tool(&["work", "next"]);
    std::env::remove_var("DACC_EXECUTOR");
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.stdout.contains("admission-denied"),
        "{}",
        refused.output()
    );
    assert!(refused.stdout.contains("a-limited"), "{}", refused.output());
    assert!(
        refused.stdout.contains("irreversible execution"),
        "{}",
        refused.output()
    );

    // Контроль: тот же радиус работы берётся профилем с правом.
    std::env::set_var("DACC_EXECUTOR", "a-full");
    let allowed = repo.tool(&["work", "next"]);
    std::env::remove_var("DACC_EXECUTOR");
    assert_eq!(allowed.code, 0, "{}", allowed.output());
    assert!(
        allowed.stdout.contains("work w-001 taken"),
        "{}",
        allowed.output()
    );
}
