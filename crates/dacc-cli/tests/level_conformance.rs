//! `conformance` печатает требования уровней подсистемы с отметкой выполнения
//! и причиной (ADR-2026-065, работа w-level-executor), в тексте и в JSON.

mod common;

use common::TempRepo;

/// Член `alpha` с компонентом в Cli, таксономия, запись уровня L2 для Cli и
/// работа в Cli; снимок порождён. Журнала нет: L1 выполнен, L2 — нет.
fn repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/alpha/src/lib.rs", "//! Member.\n");
    repo.write(
        "doc/component/c-alpha.rs",
        "dacc_work::component!(\"c-alpha\",\n    member: crate::workspace::alpha,\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: RulesEntry::Exempt,\n);\n",
    );
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n    Team => [Core],\n}\n",
    );
    repo.write(
        "doc/level/level-cli.rs",
        "dacc_work::level!(\"level-cli\",\n    subsystem: taxon!(Subsystem, Cli),\n    level: Level::L2,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(\"w-001\",\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Specification(crate::rfc::rfc-001),\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход.\"),\n);\n",
    );
    let emit = repo.tool(&["emit", "workspace"]);
    assert_eq!(emit.code, 0, "{}", emit.output());
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "[CHORE](cli): уровень"]);
    repo
}

/// Красный до работы: `conformance` печатал только счётчики. Теперь под
/// строкой подсистемы идут требования: выполненные с ✓, невыполненные с ✗ и
/// причиной, в том числе выше объявленного уровня.
#[test]
fn text_marks_every_requirement_with_its_reason() {
    let run = repo("level-conf-text").tool(&["conformance"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let out = run.stdout;
    assert!(out.contains("cli [L2]: 0 decisions, 1 works"), "{out}");
    let row = |id: &str| {
        out.lines()
            .find(|line| line.contains(id))
            .unwrap_or_else(|| panic!("нет требования {id}:\n{out}"))
            .to_owned()
    };
    assert!(row("l1-components").contains('✓'), "{out}");
    assert!(row("l1-taxonomy").contains('✓'), "{out}");
    let journal = row("l2-journal");
    assert!(
        journal.contains('✗') && journal.contains("no landed work"),
        "{journal}"
    );
    let debt = row("l3-debt-capacity");
    assert!(
        debt.contains('✗') && debt.contains("no `debt_capacity` key"),
        "{debt}"
    );
    let honest = row("l4-flow-metrics");
    assert!(
        honest.contains('✗') && honest.contains("not yet verifiable by this DACC version"),
        "{honest}"
    );
    assert!(out.contains("verified: L1"), "{out}");
}

#[test]
fn json_carries_the_requirements_and_the_verified_level() {
    let run = repo("level-conf-json").tool(&["conformance", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let out = run.stdout;
    assert!(out.contains("\"verified\": \"L1\""), "{out}");
    assert!(out.contains("\"requirements\": ["), "{out}");
    assert!(
        out.contains("{\"level\": \"L1\", \"id\": \"l1-taxonomy\", \"met\": true, \"required\": true, \"reason\": null}"),
        "{out}"
    );
    assert!(
        out.contains("\"id\": \"l3-debt-capacity\", \"met\": false, \"required\": false, \"reason\": \"no `debt_capacity` key"),
        "{out}"
    );
}
