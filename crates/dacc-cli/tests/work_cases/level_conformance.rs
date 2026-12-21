//! `conformance` печатает требования уровней подсистемы с отметкой выполнения
//! и причиной (ADR-2026-065, работа w-level-executor), в тексте и в JSON.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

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
    // Требование метрик потока судит данные журнала; журнала нет — нечего считать.
    let flow = row("l4-flow-metrics");
    assert!(
        flow.contains('✗') && flow.contains("holds no landed work"),
        "{flow}"
    );
    // Независимость проверки (работа w-land-independence) судит профили допуска;
    // профилей нет — отказ называет это, а не «пока не проверяется».
    let independence = row("l4-review-independence");
    assert!(
        independence.contains('✗') && independence.contains("0 distinct identities"),
        "{independence}"
    );
    assert!(out.contains("verified: L1"), "{out}");
}

/// Журнал событий работы w-001: начата, проверена, приземлена; `executor` —
/// профиль приземления (пусто — поле не пишется).
fn journal_of_w_001(executor: &str) -> String {
    let tree = "a".repeat(40);
    let by = if executor.is_empty() {
        String::new()
    } else {
        format!("executor = \"{executor}\"\n")
    };
    format!(
        "[[events]]\nevent = \"started\"\nwork = \"w-001\"\nat = \"2026-10-10T10:00:00Z\"\n[[events]]\nevent = \"gate\"\nwork = \"w-001\"\nat = \"2026-10-10T10:01:00Z\"\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n{by}[[events]]\nevent = \"landed\"\nwork = \"w-001\"\nat = \"2026-10-10T10:02:00Z\"\ncommit = \"{}\"\ntree = \"{tree}\"\n{by}",
        "b".repeat(40)
    )
}

/// Красный до работы: строка `l4-flow-metrics` была заглушкой «пока не
/// проверяется». Теперь она судит данные, из которых метрики потока считают:
/// приземление называет исполнителя и у работы есть начало и конец. Журнал без
/// исполнителя метрик не прокормит, с исполнителем — прокормит.
#[test]
fn the_flow_metrics_requirement_judges_the_journal_data() {
    let repo = repo("level-conf-flow");
    let row = |repo: &TempRepo| {
        let run = repo.tool(&["conformance"]);
        assert_eq!(run.code, 0, "{}", run.output());
        run.stdout
            .lines()
            .find(|line| line.contains("l4-flow-metrics"))
            .unwrap_or_else(|| panic!("нет требования:\n{}", run.stdout))
            .to_owned()
    };

    repo.write("doc/journal.toml", &journal_of_w_001(""));
    let anonymous = row(&repo);
    assert!(
        anonymous.contains('✗') && anonymous.contains("no landing names its executor"),
        "{anonymous}"
    );

    repo.write("doc/journal.toml", &journal_of_w_001("a-agent"));
    let named = row(&repo);
    assert!(named.contains('✓'), "{named}");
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
