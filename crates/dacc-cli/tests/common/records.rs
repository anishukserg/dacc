//! Реестр с одной записью каждого вида для сценариев слоя доступа (работа
//! w-access-new-records): заявки всех исходов, компоненты с входом `Macro` и
//! `Exempt`, правила с долгом и без, а также записи, на которые они ссылаются.
#![expect(unreachable_pub, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use super::json::{parse, Json};
use super::TempRepo;

/// Запись заявки `intake!`.
fn intake(id: &str, title: &str, kind: &str, outcome: &str, extra: &str) -> String {
    format!(
        "use dacc_core::{{date, NonEmptyStr}};\nuse dacc_work::{{IntakeKind, IntakeOutcome}};\n\n\
         {extra}dacc_work::intake!(\"{id}\",\n    title: NonEmptyStr::new(\"{title}\"),\n    \
         kind: IntakeKind::{kind},\n    source: NonEmptyStr::new(\"Пилот, 2026-10-18\"),\n    \
         owner: crate::admission::a_maintainer,\n    opened: date!(2026, 10, 18),\n    \
         due: date!(2026, 11, 15),\n    outcome: {outcome},\n);\n"
    )
}

/// Запись ограничения `limitation!` слоя `layer` (`dacc_work` или фасад `dacc`): `section` —
/// текст после заголовка как есть, например `;\n    status: LimitationStatus::Live`.
pub fn limitation_in(layer: &str, slug: &str, title: &str, section: &str) -> String {
    format!(
        "{layer}::limitation!({slug:?},\n    title: NonEmptyStr::new({title:?}),\n    \
         violated: NonEmptyStr::new(\"Расхождение\"){section}\n);\n"
    )
}

/// Запись ограничения `limitation!` прямой формы реестра.
pub fn limitation(slug: &str, title: &str, section: &str) -> String {
    limitation_in("dacc_work", slug, title, section)
}

/// Запись компонента `component!`.
fn component(id: &str, member: &str, subsystem: &str, owner: &str, rules: &str) -> String {
    format!(
        "dacc_work::component!(\"{id}\",\n    member: crate::workspace::{member},\n    \
         subsystem: taxon!(Subsystem, {subsystem}),\n    owner: taxon!(Team, {owner}),\n    \
         rules: {rules},\n);\n"
    )
}

/// Запись правила `rule!`.
fn rule(id: &str, measure: &str, known: &str) -> String {
    format!(
        "dacc_work::rule!(\"{id}\",\n    origin: crate::adr::adr_2026_001,\n    \
         measure: {measure},\n    known: {known},\n);\n"
    )
}

/// Реестр с одной записью каждого вида и записями, на которые они ссылаются.
pub fn registry(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha-core", "snake_pkg"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), "//! Member.\n");
    }
    let emitted = repo.tool(&["emit", "workspace"]);
    assert_eq!(emitted.code, 0, "{}", emitted.output());
    repo.write(
        "doc/adr/adr-2026-001.rs",
        "dacc_knowledge::adr!(\n    title: \"Решение\",\n    status: DocStatus::Active,\n);\n",
    );
    repo.write(
        "doc/invariant/i-answers.rs",
        "dacc_knowledge::invariant!(\"i-answers\",\n    statement: NonEmptyStr::new(\"Ответ называет запись\"),\n);\n",
    );
    repo.write(
        "doc/admission/a-maintainer.rs",
        "dacc_work::admission!(\"a-maintainer\",\n    loosen: true,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(\"w-001\",\n    title: NonEmptyStr::new(\"Работа заявки\"),\n    slice: crate::slice::s_001,\n    origin: WorkOrigin::Request(crate::intake::i_became),\n    taxon: taxon!(Subsystem, Access),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход.\"),\n);\n",
    );
    // Комментарии записи — не поля: срок и исход читаются из значений.
    let decoy = "// due: date!(2020, 1, 1)\n// outcome: IntakeOutcome::Open\n";
    for (id, title, kind, outcome, extra) in [
        (
            "i-answered",
            "Заявка отвечена",
            "Question",
            "IntakeOutcome::Answered { by: KnowledgeRef::Invariant(crate::invariant::i_answers) }",
            "",
        ),
        (
            "i-became",
            "Заявка стала работой",
            "Request",
            "IntakeOutcome::BecameWork(crate::work::w_001)",
            decoy,
        ),
        (
            "i-decided",
            "Заявка решена",
            "Question",
            "IntakeOutcome::DecidedBy(crate::adr::adr_2026_001)",
            "",
        ),
        (
            "i-noted",
            "Заявка принята к сведению",
            "Observation",
            "IntakeOutcome::Noted { reason: NonEmptyStr::new(\"Принято к сведению\") }",
            "",
        ),
        (
            "i-open",
            "Заявка открыта",
            "Proposal",
            "IntakeOutcome::Open",
            "",
        ),
    ] {
        repo.write(
            &format!("doc/intake/{id}.rs"),
            &intake(id, title, kind, outcome, extra),
        );
    }
    repo.write(
        "doc/component/c-alpha-core.rs",
        &component(
            "c-alpha-core",
            "alpha_core",
            "Cli",
            "Core",
            "RulesEntry::Macro",
        ),
    );
    repo.write(
        "doc/component/c-snake-pkg.rs",
        &component(
            "c-snake-pkg",
            "snake_pkg",
            "Access",
            "Maintainers",
            "RulesEntry::Exempt {\n        reason: NonEmptyStr::new(\"не подключён\"),\n    }",
        ),
    );
    repo.write(
        "doc/rule/r-file-size.rs",
        &rule(
            "r-file-size",
            "dacc_rules::Measure::FileLines { limit: 500, test_limit: 400 }",
            "&[]",
        ),
    );
    repo.write(
        "doc/rule/r-no-env.rs",
        &rule(
            "r-no-env",
            "dacc_rules::Measure::ForbiddenPattern { pattern: \"std::env::var\", scope: &[\"src/**\", \"!src/settings/**\"], production_only: true }",
            "&[dacc_work::Known { path: \"crates/alpha-core/src/a.rs\", measure: 3, discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_001) }]",
        ),
    );
    repo
}

/// Ответ `--format json` целиком разобран как один объект.
pub fn json(repo: &TempRepo, args: &[&str]) -> Json {
    let mut full = args.to_vec();
    full.extend(["--format", "json"]);
    let run = repo.tool(&full);
    assert_eq!(run.code, 0, "{args:?}: {}", run.output());
    parse(&run.stdout)
}

/// Текстовый ответ: код нуль, вывод строкой.
pub fn text(repo: &TempRepo, args: &[&str]) -> String {
    let run = repo.tool(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.output());
    run.stdout
}

pub fn assert_has(output: &str, expected: &[&str]) {
    for line in expected {
        assert!(output.contains(line), "нет {line:?} в:\n{output}");
    }
}
