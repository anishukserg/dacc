//! Гейт `dialect_governance` AngaraBase (строка 121 PILOT-REPORT.md) на атоме шаблона (работа w-pattern-string-literal).
//!
//! Источник, правило и отличия от скрипта описаны в `angarabase_gate_direct_env.rs`; здесь — гейт
//! и его фикстура с положительными и отрицательными контролями.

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

/// Правило из строки отчёта: литерал, равный имени переменной, нигде, кроме `ast_parser.rs`; тестовый
/// код скрипт тоже смотрит, поэтому `production_only` выключен, а область — все файлы обхода.
fn dialect_rule() -> Rule {
    Rule::new(
        "r-dialect",
        MeasureBuf::ForbiddenPattern {
            pattern: r#""ANGARABASE_SQL_DIALECT_PROFILE""#.to_owned(),
            scope: vec!["**".to_owned(), "!src/sql/ast_parser.rs".to_owned()],
            production_only: false,
        },
    )
    .with_members(&["engine-sql"])
}

fn dialect_fixture() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The engine.\n");
    // Исключённый файл: объявление имени и чтение через константу.
    f.file(
        "src/sql/ast_parser.rs",
        &text(&[
            "pub const ENV_DIALECT_PROFILE: &str = \"ANGARABASE_SQL_DIALECT_PROFILE\";",
            "pub fn profile() -> Option<String> { std::env::var(ENV_DIALECT_PROFILE).ok() }",
        ]),
    );
    // Положительные контроли: чтение по имени, константа, сырая строка, литерал в тестовом модуле
    // и в каталоге `tests/`.
    f.file(
        "src/sql/other.rs",
        &text(&[
            "pub fn read() {",
            "    let _ = std::env::var(\"ANGARABASE_SQL_DIALECT_PROFILE\");",
            "}",
        ]),
    );
    f.file(
        "src/sql/consts.rs",
        &text(&[
            "pub const A: &str = \"ANGARABASE_SQL_DIALECT_PROFILE\";",
            "pub const B: &str = r#\"ANGARABASE_SQL_DIALECT_PROFILE\"#;",
            "#[cfg(test)]",
            "mod tests {",
            "    const C: &str = \"ANGARABASE_SQL_DIALECT_PROFILE\";",
            "}",
        ]),
    );
    f.file(
        "tests/it.rs",
        &text(&["const D: &str = \"ANGARABASE_SQL_DIALECT_PROFILE\";"]),
    );
    // Упоминания, которые находит подстрока скрипта, а литерал правила нет.
    f.file(
        "src/sql/prose.rs",
        &text(&[
            "//! ANGARABASE_SQL_DIALECT_PROFILE selects the dialect.",
            "// see ANGARABASE_SQL_DIALECT_PROFILE",
            "pub const LONGER: &str = \"ANGARABASE_SQL_DIALECT_PROFILE_V2\";",
            "pub const SHELL: &str = \"export ANGARABASE_SQL_DIALECT_PROFILE=1\";",
            "pub const LOWER: &str = \"angarabase_sql_dialect_profile\";",
            "pub fn glued() -> String { format!(\"{}_PROFILE\", \"ANGARABASE_SQL_DIALECT\") }",
        ]),
    );
    f
}

#[test]
fn dialect_governance_names_the_literal_everywhere_but_in_the_excluded_file() {
    let f = dialect_fixture();
    let errors = judge(&f, "engine-sql", &[dialect_rule()], &[]);
    assert_eq!(
        places(&errors),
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
            .all(|e| e.contains(r#"pattern `"ANGARABASE_SQL_DIALECT_PROFILE"` forbidden"#)),
        "{errors:#?}"
    );
}

/// Исключённый файл молчит, но не от слепоты: без исключения он назван; проза и длинные значения
/// правилом не считаются (отличие от подстроки скрипта).
#[test]
fn dialect_governance_differs_from_the_script_on_prose_and_longer_values() {
    let f = dialect_fixture();
    let rule = dialect_rule();
    let errors = judge(&f, "engine-sql", std::slice::from_ref(&rule), &[]);
    let named: Vec<&str> = errors
        .iter()
        .map(|e| e.split(": ").next().unwrap())
        .collect();
    assert!(!named.contains(&"src/sql/ast_parser.rs"), "{errors:#?}");
    assert!(!named.contains(&"src/sql/prose.rs"), "{errors:#?}");
    let without_exclusion = Rule::new(
        "r-dialect",
        MeasureBuf::ForbiddenPattern {
            pattern: r#""ANGARABASE_SQL_DIALECT_PROFILE""#.to_owned(),
            scope: vec!["**".to_owned()],
            production_only: false,
        },
    );
    let wide = places(&judge(&f, "engine-sql", &[without_exclusion], &[]));
    assert!(
        wide.contains(&("src/sql/ast_parser.rs".to_owned(), 1)),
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
            pattern: r#""ANGARABASE_SQL_DIALECT_PROFILE""#.to_owned(),
            scope: vec!["src/sql/ast_parser.rs".to_owned()],
            production_only: false,
            mode: "exact".to_owned(),
        },
    )
    .with_members(&["engine-sql"]);
    let pin = [AllowEntry {
        rule: "r-dialect-floor".to_owned(),
        path: "src/sql/ast_parser.rs".to_owned(),
        measure: 1,
        discharge: "w-floor".to_owned(),
    }];
    let f = dialect_fixture();
    assert!(judge(&f, "engine-sql", std::slice::from_ref(&inventory), &pin).is_empty());
    f.file("src/sql/ast_parser.rs", "pub fn profile() {}\n");
    let vanished = judge(&f, "engine-sql", std::slice::from_ref(&inventory), &pin);
    assert_eq!(vanished.len(), 1, "{vanished:#?}");
    f.file(
        "src/sql/ast_parser.rs",
        "pub const A: &str = \"ANGARABASE_SQL_DIALECT_PROFILE\";\npub const B: &str = \"ANGARABASE_SQL_DIALECT_PROFILE\";\n",
    );
    let doubled = judge(&f, "engine-sql", std::slice::from_ref(&inventory), &pin);
    assert_eq!(doubled.len(), 1, "{doubled:#?}");
}
