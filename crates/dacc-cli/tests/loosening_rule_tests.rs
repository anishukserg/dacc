//! Тестовые пути правила как ручки ослабления (ADR-2026-061 и 068, работа w-rule-test-paths): чем
//! больше файлов правило считает тестовыми, тем меньше производственного кода оно судит, то есть
//! мягче. Добавленный шаблон и переход от пустого поля к списку — ручка `tests widened`, переписанный
//! шаблон — `tests changed`; снятый шаблон и переход от списка к пустому полю строже и трейлера
//! `Dacc-Loosen` не требуют. Оба пути держат правило: команда commit (хук commit-msg по индексу) и
//! `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

const SIZE: &str = "r-size\tfile-lines\tlimit=500,test_limit=500";

fn rules(line: &str) -> String {
    format!("{HEADER}{line}\n")
}

/// Правило `file-lines` с тестовыми путями `tests` (через `;`; пусто — поля нет).
fn size(tests: &str) -> String {
    if tests.is_empty() {
        rules(SIZE)
    } else {
        rules(&format!("{SIZE},tests={tests}"))
    }
}

/// Добавленный шаблон при прежних и переход от пустого поля к списку — ручка `tests widened`,
/// по одной на каждый добавленный шаблон.
#[test]
fn an_added_glob_is_a_loosening_one_knob_per_glob() {
    loosens(
        "tests-glob-added",
        &size("**/tests_*.rs"),
        &Change::Rules(&size("**/tests_*.rs;**/test_*.rs")),
        "dacc.rules tests widened",
        &["r-size", "added `**/test_*.rs`"],
    );
    loosens(
        "tests-from-absent",
        &size(""),
        &Change::Rules(&size("**/tests_*.rs;**/test_*.rs")),
        "dacc.rules tests widened",
        &["r-size", "added `**/tests_*.rs`", "added `**/test_*.rs`"],
    );
    // Правило с тестовыми путями у меры с шаблоном: тот же ослабляющий шаг.
    let forbidden = |tests: &str| {
        rules(&format!(
            "r-env\tforbidden-pattern\tpattern=Rc,scope=src/**,production_only=true{tests}"
        ))
    };
    loosens(
        "tests-forbidden-added",
        &forbidden(",tests=**/test_*.rs"),
        &Change::Rules(&forbidden(",tests=**/test_*.rs;**/*_tests/**")),
        "dacc.rules tests widened",
        &["r-env", "added `**/*_tests/**`"],
    );
}

/// Переписанный шаблон — снятый и добавленный вместе: области не сравнить, ручка одна, `tests
/// changed`.
#[test]
fn a_rewritten_glob_is_a_changed_knob() {
    loosens(
        "tests-glob-rewritten",
        &size("**/tests_*.rs;**/old/**"),
        &Change::Rules(&size("**/tests_*.rs;**/new/**")),
        "dacc.rules tests changed",
        &["r-size", "removed `**/old/**`", "added `**/new/**`"],
    );
}

/// Меньше тестовых файлов строже: снятый шаблон и поле, убранное целиком, трейлера не требуют.
#[test]
fn a_removed_glob_or_an_emptied_field_is_not_a_loosening() {
    let two = size("**/tests_*.rs;**/test_*.rs");
    tightens(
        "tests-glob-removed",
        &two,
        &Change::Rules(&size("**/tests_*.rs")),
    );
    tightens("tests-field-removed", &two, &Change::Rules(&size("")));
}

/// Каждая ослабленная часть правила названа в одном отказе: предел, область и тестовые пути.
#[test]
fn the_tests_knob_is_named_beside_the_other_loosened_parts() {
    let from = rules(&format!("{SIZE},scope=src/**;tests/**,tests=**/a.rs"));
    let to =
        rules("r-size\tfile-lines\tlimit=900,test_limit=500,scope=src/**,tests=**/a.rs;**/b.rs");
    loosens(
        "tests-all-knobs",
        &from,
        &Change::Rules(&to),
        "dacc.rules limit raised",
        &[
            "limit 500 -> 900",
            "scope narrowed",
            "removed `tests/**`",
            "tests widened",
            "added `**/b.rs`",
        ],
    );
}
