//! Ось предмета правила (решение 59): шаги калитки объявляют предмет —
//! форма, поведение или переход — в `help --format json`, а `survey`
//! сосчитывает их и называет шаги о форме, исполняемые вне компилятора.

use crate::common;

use common::TempRepo;

/// Репозиторий с одной записью правила: `survey` считает её как правило о форме.
fn repo_with_rule(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/rule/r-sample.rs",
        "dacc_work::rule!(\"r-sample\",\n    origin: crate::adr::adr_2026_040,\n    measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 },\n    known: &[],\n);\n",
    );
    // survey читает план: без каталога работ он отказывает.
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(\"w-001\",\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Specification(crate::rfc::rfc-001),\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход первой работы.\"),\n);\n",
    );
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): правило"]);
    repo
}

/// Каждый шаг калитки в машинном контракте несёт предмет из трёх допустимых.
#[test]
fn help_lists_gate_steps_each_with_a_subject() {
    let repo = repo_with_rule("subject-help");
    let help = repo.tool(&["help", "--format", "json"]);
    assert_eq!(help.code, 0, "{}", help.output());
    assert!(
        help.stdout.contains("\"gate_steps\""),
        "в контракте нет шагов калитки:\n{}",
        help.output()
    );
    let steps = help.stdout.matches("\"subject\": \"").count();
    assert_eq!(steps, 19, "шагов с предметом: {steps}\n{}", help.output());
    for subject in ["form", "behaviour", "transition"] {
        assert!(
            help.stdout.contains(&format!("\"subject\": \"{subject}\"")),
            "нет шага с предметом {subject}\n{}",
            help.output()
        );
    }
    // Каждый предмет — один из трёх; другого значения нет.
    let others = help
        .stdout
        .split("\"subject\": \"")
        .skip(1)
        .filter(|rest| {
            !["form\"", "behaviour\"", "transition\""]
                .iter()
                .any(|ok| rest.starts_with(ok))
        })
        .count();
    assert_eq!(others, 0, "{}", help.output());
}

/// survey печатает раздел предметов: число записей rule!, шаги по предметам и
/// перечень шагов о форме вне компилятора.
#[test]
fn survey_prints_the_subjects_section() {
    let repo = repo_with_rule("subject-survey");
    let survey = repo.tool(&["survey"]);
    assert_eq!(survey.code, 0, "{}", survey.output());
    let out = survey.output();
    assert!(out.contains("subjects:"), "{out}");
    assert!(out.contains("rule records (form): 1"), "{out}");
    assert!(out.contains("gate steps, form: 11"), "{out}");
    assert!(out.contains("gate steps, behaviour: 6"), "{out}");
    assert!(out.contains("gate steps, transition: 2"), "{out}");
    assert!(out.contains("form outside the compiler:"), "{out}");
    assert!(out.contains("markdown-links"), "{out}");
    assert!(out.contains("deny"), "{out}");
}
