//! Ёмкость долга (ADR-2026-065, работа w-debt-capacity): `debt_capacity` в
//! `dacc.toml` ограничивает число записей `known` всех `rule!`. Превышение —
//! отказ калитки с кодом `debt-over-capacity`; `cargo dacc status` показывает
//! ту же меру. Нет ключа — нет проверки (ключ требует уровень L3, это работа
//! уровней).
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::TempRepo;

/// Запись правила размера: не больше 5 production-строк в файле; `known` —
/// по одной записи долга на файл `crates/alpha/src/d<i>.rs`.
fn record(debts: usize) -> String {
    let mut known = String::new();
    for i in 0..debts {
        known.extend([
            "        dacc_work::Known {\n            path: \"crates/alpha/src/d",
            &i.to_string(),
            ".rs\",\n            measure: 7,\n            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_gate),\n        },\n",
        ]);
    }
    format!(
        "dacc_work::rule!(\"r-file-size\",\n    origin: crate::adr::adr_direct_plan,\n    measure: dacc_rules::Measure::FileLines {{ limit: 5, test_limit: 10 }},\n    known: &[\n{known}    ],\n);\n"
    )
}

/// Файл в семь строк (с первой строкой документации): мера записи долга при пределе 5.
const SIX: &str = "//! Member.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\n";

const WITH_CALL: &str = "//! Member.\nmacro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Рабочее пространство из одного члена `alpha` с `debts` записями известного
/// долга, проекции порождены; `toml` — содержимое `dacc.toml` сверх команды
/// проекта.
fn debt_repo(name: &str, debts: usize, toml: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/alpha/src/lib.rs", WITH_CALL);
    for i in 0..debts {
        repo.write(&format!("crates/alpha/src/d{i}.rs"), SIX);
    }
    repo.write(
        "doc/component/c-alpha.rs",
        "dacc_work::component!(\"c-alpha\",\n    member: crate::workspace::alpha,\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: RulesEntry::Macro,\n);\n",
    );
    // Скан сверяет исполнителя долга с реестром: работа должна существовать.
    repo.write(
        "doc/work/w-split-gate.rs",
        "dacc_work::work!(\"w-split-gate\", title: NonEmptyStr::new(\"x\"),);",
    );
    repo.write("doc/rule/r-file-size.rs", &record(debts));
    repo.write("dacc.toml", &format!("gate_command = \"true\"\n{toml}"));
    for target in ["workspace", "rules"] {
        let emit = repo.tool(&["emit", target]);
        assert_eq!(emit.code, 0, "{}", emit.output());
    }
    repo
}

/// Три записи долга при ёмкости два: отказ называет число и ёмкость, несёт код
/// и строку исправления — в тексте и в JSON.
#[test]
fn debt_over_the_capacity_is_refused_with_the_count_and_the_capacity() {
    let repo = debt_repo("debt-over", 3, "debt_capacity = \"2\"\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: rules: known debt 3 exceeds debt_capacity 2")
            && run.verdict().ends_with("[debt-over-capacity]"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains(
            "fix: discharge debt, or raise debt_capacity as a loosening with Dacc-Loosen\n"
        ),
        "{}",
        run.output()
    );
    let json = repo.tool(&["gate", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\":\"debt-over-capacity\""),
        "{}",
        json.output()
    );
}

/// Случай, в котором ёмкость не отказывает: репозиторий с тремя записями долга и `dacc.toml`.
struct Case {
    name: &'static str,
    toml: &'static str,
}

const CASES: [Case; 2] = [
    Case {
        name: "debt-within",
        toml: "debt_capacity = \"3\"\n",
    },
    Case {
        name: "debt-no-key",
        toml: "",
    },
];

/// Калитка не называет превышение ёмкости и не падает на шаге правил.
fn passes_the_step(case: &Case) {
    let repo = debt_repo(case.name, 3, case.toml);
    let run = repo.tool(&["gate"]);
    assert!(
        !run.verdict().contains("debt-over-capacity")
            && !run.verdict().starts_with("GATE FAIL: rules"),
        "{}",
        run.output()
    );
}

/// Долг ровно в ёмкость проходит: отказ вызывает превышение, а не ключ.
#[test]
fn debt_within_the_capacity_passes_the_step() {
    passes_the_step(&CASES[0]);
}

/// Без ключа проверки нет, сколько бы долга ни было.
#[test]
fn without_the_key_there_is_no_check() {
    passes_the_step(&CASES[1]);
}

/// Статус показывает долг и ёмкость той же мерой, что калитка.
#[test]
fn status_shows_known_debt_against_the_capacity() {
    let repo = debt_repo("debt-status", 3, "debt_capacity = \"5\"\n");
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("known debt 3 of 5\n"),
        "{}",
        run.output()
    );
    let json = repo.tool(&["status", "--format", "json"]);
    assert!(
        json.stdout
            .contains("\"debt\": {\"known\": 3, \"capacity\": 5}"),
        "{}",
        json.output()
    );

    let unlimited = debt_repo("debt-status-none", 3, "");
    let run = unlimited.tool(&["status"]);
    assert!(
        run.stdout.contains("known debt 3, no debt_capacity set\n"),
        "{}",
        run.output()
    );
    let json = unlimited.tool(&["status", "--format", "json"]);
    assert!(
        json.stdout
            .contains("\"debt\": {\"known\": 3, \"capacity\": null}"),
        "{}",
        json.output()
    );
}
