//! Гейт `pg_leak_deny` пилота A (строка 105 отчёта пилота A) на атоме шаблона (работа w-pattern-string-literal).
//!
//! Источник, правило и отличия от скрипта описаны в `pilot_a_gate_direct_env.rs`; здесь — гейт
//! и его фикстура с положительными и отрицательными контролями.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{MeasureBuf, Rule};

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/gates.rs"]
mod gates;
use fixture::Fixture;
use gates::{expect, judge, places, text};

// ---------------------------------------------------------------------------------------------
// pg_leak_deny (строка 105): из шести проверок литерал нужен третьей
// ---------------------------------------------------------------------------------------------

/// Третья проверка скрипта: `pg_catalog.` в строках SQL ядра. Область — `src/` минус файлы
/// адаптерного слоя: шесть синтетических масок, повторяющих форму исключений скрипта (два файла
/// одного каталога, файл и одноимённый каталог, одиночный файл, каталог целиком; имена вымышлены),
/// члены `pilot-a` и `engine-g`, `production_only` выключен: скрипт смотрит весь `src/`, в том
/// числе тестовые модули.
fn pg_rule() -> Rule {
    Rule::new(
        "r-pg-catalog",
        MeasureBuf::ForbiddenPattern {
            pattern: r#""pg_catalog."*"#.to_owned(),
            scope: [
                "src/**",
                "!src/virtual_index/pg_cache.rs",
                "!src/virtual_index/pg_checks.rs",
                "!src/compat_map.rs",
                "!src/compat_map/**",
                "!src/wire_error.rs",
                "!src/kernel_api/**",
            ]
            .map(str::to_owned)
            .to_vec(),
            production_only: false,
        },
    )
    .with_members(&["pilot-a", "engine-g"])
}

fn pg_fixture() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! The core.\n");
    // Положительные контроли: строка, начинающаяся с `pg_catalog.`, в обычной и сырой записи, в
    // аргументе вызова и в тестовом модуле.
    f.file(
        "src/query.rs",
        &text(&[
            "pub const Q1: &str = \"pg_catalog.pg_class\";",
            "pub const Q2: &str = r\"pg_catalog.pg_type\";",
            "pub fn q3() -> Row { run(\"pg_catalog.pg_namespace\") }",
            "#[cfg(test)]",
            "mod tests { const T: &str = \"pg_catalog.pg_proc\"; }",
        ]),
    );
    // Граница: скрипт ловит эти строки, атом по началу нет.
    f.file(
        "src/missed.rs",
        &text(&[
            "pub const M1: &str = \"SELECT * FROM pg_catalog.pg_class\";",
            "pub const M2: &str = \"select oid from pg_catalog.pg_type\";",
            "pub fn m3(s: &S) -> usize { s.pg_catalog.tables() }",
            "pub fn m4() { let _ = 1; } // pg_catalog.",
        ]),
    );
    // Отрицательные контроли: регистр, нет точки, похожее имя, не начало.
    f.file(
        "src/clean.rs",
        &text(&[
            "pub const A: &str = \"PG_CATALOG.pg_class\";",
            "pub const B: &str = \"pg_catalog\";",
            "pub const C: &str = \"pg_catalogue.x\";",
            "pub const D: &str = \"pilot_a_sys.pg_catalog.x\";",
            "// \"pg_catalog.pg_class\" in a comment",
        ]),
    );
    // Адаптерный слой: тот же литерал, не судится.
    for path in [
        "src/virtual_index/pg_cache.rs",
        "src/virtual_index/pg_checks.rs",
        "src/compat_map.rs",
        "src/compat_map/tables.rs",
        "src/wire_error.rs",
        "src/kernel_api/mod.rs",
    ] {
        f.file(path, "pub const Q: &str = \"pg_catalog.pg_class\";\n");
    }
    f
}

#[test]
fn pg_leak_deny_check_three_names_the_strings_that_start_with_the_schema() {
    let f = pg_fixture();
    let errors = judge(&f, "engine-g", &[pg_rule()], &[]);
    assert_eq!(
        places(&errors).expect("места разбираются"),
        expect(&[("src/query.rs", &[1, 2, 3, 5])]),
        "{errors:#?}"
    );
    assert!(
        errors
            .iter()
            .all(|e| e.contains(r#"pattern `"pg_catalog."*` forbidden"#)),
        "{errors:#?}"
    );
    // Второй член списка действует так же, члены вне списка — нет.
    assert_eq!(judge(&f, "pilot-a", &[pg_rule()], &[]), errors);
    assert!(judge(&f, "app-axe", &[pg_rule()], &[]).is_empty());
}

#[test]
fn pg_leak_deny_leaves_the_adapter_zone_and_the_near_misses_alone() {
    let f = pg_fixture();
    let errors = judge(&f, "engine-g", &[pg_rule()], &[]);
    let named: Vec<&str> = errors
        .iter()
        .map(|e| e.split(": ").next().unwrap())
        .collect();
    assert_eq!(named, ["src/query.rs"], "{errors:#?}");
    // Без исключений адаптерный слой назван: молчание — от области, а не от слепоты.
    let flat = Rule::new(
        "r-pg-catalog",
        MeasureBuf::ForbiddenPattern {
            pattern: r#""pg_catalog."*"#.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: false,
        },
    );
    let wide = places(&judge(&f, "engine-g", &[flat], &[])).expect("места разбираются");
    for file in [
        "src/virtual_index/pg_cache.rs",
        "src/virtual_index/pg_checks.rs",
        "src/compat_map.rs",
        "src/compat_map/tables.rs",
        "src/wire_error.rs",
        "src/kernel_api/mod.rs",
    ] {
        assert!(wide.contains(&(file.to_owned(), 1)), "{file}: {wide:?}");
    }
}

/// Граница названа: `pg_catalog.` в середине строки, в коде и в хвостовом комментарии скрипт ловит,
/// а правило — нет. Атом «по началу» этого не выражает; нужен атом «содержит», которого в языке нет.
#[test]
fn pg_leak_deny_does_not_see_the_schema_in_the_middle_of_a_string() {
    let f = pg_fixture();
    let found = places(&judge(&f, "engine-g", &[pg_rule()], &[])).expect("места разбираются");
    assert!(
        !found.iter().any(|(path, _)| path == "src/missed.rs"),
        "{found:?}"
    );
    // Нет и обходного пути: строка целиком другим атомом той же длины не ловится.
    let exact = Rule::new(
        "r-pg-exact",
        MeasureBuf::ForbiddenPattern {
            pattern: r#""SELECT * FROM pg_catalog.pg_class""#.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: false,
        },
    );
    let one = places(&judge(&f, "engine-g", &[exact], &[])).expect("места разбираются");
    assert_eq!(one, expect(&[("src/missed.rs", &[1])]));
}
