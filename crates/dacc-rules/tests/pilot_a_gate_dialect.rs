//! Гейт `dialect_governance` пилота A (строка 121 отчёта пилота A) на атоме шаблона (работа w-pattern-string-literal).
//!
//! Источник, правило и отличия от скрипта описаны в `pilot_a_gate_direct_env.rs`; здесь — гейт
//! и его фикстура с положительными и отрицательными контролями.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{AllowEntry, MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/gates.rs"]
mod gates;
use fixture::Fixture;
use gates::{expect, judge, places, text};

// ---------------------------------------------------------------------------------------------
// dialect_governance (строка 121): точный литерал везде, кроме одного файла
// ---------------------------------------------------------------------------------------------

/// Правило из строки отчёта: литерал, равный имени переменной, нигде, кроме одного файла (в фикстуре
/// это синтетический `src/sql/grammar.rs` — замена исключённого файла скрипта той же глубины); тестовый
/// код скрипт тоже смотрит, поэтому `production_only` выключен, а область — все файлы обхода.
fn dialect_rule() -> Rule {
    Rule::new(
        "r-dialect",
        MeasureBuf::ForbiddenPattern {
            pattern: r#""PILOT_A_RUN_PROFILE""#.to_owned(),
            scope: vec!["**".to_owned(), "!src/sql/grammar.rs".to_owned()],
            production_only: false,
        },
    )
    .with_members(&["engine-g"])
}

fn dialect_fixture() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    // Исключённый файл: объявление имени и чтение через константу.
    f.file(
        "src/sql/grammar.rs",
        &text(&[
            "pub const ENV_RUN_PROFILE: &str = \"PILOT_A_RUN_PROFILE\";",
            "pub fn profile() -> Option<String> { std::env::var(ENV_RUN_PROFILE).ok() }",
        ]),
    );
    // Положительные контроли: чтение по имени, константа, сырая строка, литерал в тестовом модуле
    // и в каталоге `tests/`.
    f.file(
        "src/sql/other.rs",
        &text(&[
            "pub fn read() {",
            "    let _ = std::env::var(\"PILOT_A_RUN_PROFILE\");",
            "}",
        ]),
    );
    f.file(
        "src/sql/consts.rs",
        &text(&[
            "pub const A: &str = \"PILOT_A_RUN_PROFILE\";",
            "pub const B: &str = r#\"PILOT_A_RUN_PROFILE\"#;",
            "#[cfg(test)]",
            "mod tests {",
            "    const C: &str = \"PILOT_A_RUN_PROFILE\";",
            "}",
        ]),
    );
    f.file(
        "tests/it.rs",
        &text(&["const D: &str = \"PILOT_A_RUN_PROFILE\";"]),
    );
    // Упоминания, которые находит подстрока скрипта, а литерал правила нет.
    f.file(
        "src/sql/prose.rs",
        &text(&[
            "//! PILOT_A_RUN_PROFILE selects the dialect.",
            "// see PILOT_A_RUN_PROFILE",
            "pub const LONGER: &str = \"PILOT_A_RUN_PROFILE_V2\";",
            "pub const SHELL: &str = \"export PILOT_A_RUN_PROFILE=1\";",
            "pub const LOWER: &str = \"pilot_a_run_profile\";",
            "pub fn glued() -> String { format!(\"{}_PROFILE\", \"PILOT_A_RUN\") }",
        ]),
    );
    f
}

#[test]
fn dialect_governance_names_the_literal_everywhere_but_in_the_excluded_file() {
    let f = dialect_fixture();
    let errors = judge(&f, "engine-g", &[dialect_rule()], &[]);
    assert_eq!(
        places(&errors).expect("места разбираются"),
        expect(&[
            ("src/sql/other.rs", &[2]),
            ("src/sql/consts.rs", &[1, 2, 5]),
            ("tests/it.rs", &[1]),
        ]),
        "{errors:#?}"
    );
    assert!(
        errors
            .iter()
            .all(|e| e.contains(r#"pattern `"PILOT_A_RUN_PROFILE"` forbidden"#)),
        "{errors:#?}"
    );
}

/// Исключённый файл молчит, но не от слепоты: без исключения он назван; проза и длинные значения
/// правилом не считаются (отличие от подстроки скрипта).
#[test]
fn dialect_governance_differs_from_the_script_on_prose_and_longer_values() {
    let f = dialect_fixture();
    let rule = dialect_rule();
    let errors = judge(&f, "engine-g", std::slice::from_ref(&rule), &[]);
    let named: Vec<&str> = errors
        .iter()
        .map(|e| e.split(": ").next().unwrap())
        .collect();
    assert!(!named.contains(&"src/sql/grammar.rs"), "{errors:#?}");
    assert!(!named.contains(&"src/sql/prose.rs"), "{errors:#?}");
    let without_exclusion = Rule::new(
        "r-dialect",
        MeasureBuf::ForbiddenPattern {
            pattern: r#""PILOT_A_RUN_PROFILE""#.to_owned(),
            scope: vec!["**".to_owned()],
            production_only: false,
        },
    );
    let wide =
        places(&judge(&f, "engine-g", &[without_exclusion], &[])).expect("места разбираются");
    assert!(
        wide.contains(&("src/sql/grammar.rs".to_owned(), 1)),
        "{wide:?}"
    );
    assert!(
        !wide.iter().any(|(path, _)| path == "src/sql/prose.rs"),
        "{wide:?}"
    );
}

/// Пол скрипта («ноль вхождений имени в `crates/` — не зелёный, а слепой гейт») закрепление выражает:
/// инвентарь с режимом `exact` на исключённом файле держит ровно одно вхождение, и пропажа константы
/// или появление второго читается ошибкой.
#[test]
fn an_inventory_on_the_excluded_file_plays_the_role_of_the_scripts_anti_vacuity_floor() {
    let inventory = Rule::new(
        "r-dialect-floor",
        MeasureBuf::PatternInventory {
            pattern: r#""PILOT_A_RUN_PROFILE""#.to_owned(),
            scope: vec!["src/sql/grammar.rs".to_owned()],
            production_only: false,
            mode: "exact".to_owned(),
        },
    )
    .with_members(&["engine-g"]);
    let pin = [AllowEntry {
        rule: "r-dialect-floor".to_owned(),
        path: "src/sql/grammar.rs".to_owned(),
        measure: 1,
        discharge: "w-floor".to_owned(),
    }];
    let f = dialect_fixture();
    assert!(judge(&f, "engine-g", std::slice::from_ref(&inventory), &pin).is_empty());
    f.file("src/sql/grammar.rs", "pub fn profile() {}\n");
    let vanished = judge(&f, "engine-g", std::slice::from_ref(&inventory), &pin);
    assert_eq!(vanished.len(), 1, "{vanished:#?}");
    f.file(
        "src/sql/grammar.rs",
        "pub const A: &str = \"PILOT_A_RUN_PROFILE\";\npub const B: &str = \"PILOT_A_RUN_PROFILE\";\n",
    );
    let doubled = judge(&f, "engine-g", std::slice::from_ref(&inventory), &pin);
    assert_eq!(doubled.len(), 1, "{doubled:#?}");
}
