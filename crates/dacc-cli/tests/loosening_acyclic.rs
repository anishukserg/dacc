//! Параметр меры `Acyclic` как ручка ослабления (ADR-2026-061 и 068, работа w-rule-acyclic): виды
//! называют, какие рёбра образуют проверяемый граф, и исключённый из проверки вид — ослабление, потому
//! что цикл, замкнутый им, больше не виден. Включённый вид, весь набор явно и новое правило ничего не
//! разрешают. Оба пути держат правило: команда commit (хук commit-msg по индексу) и
//! `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

/// Проекция правил с одним правилом `Acyclic`. Идентификатор тот же `r-env`, что в основе: на него
/// ссылается список долга, который строит `base`. Пустой перечень — граф по всем видам.
fn rules(kinds: &str) -> String {
    format!("{HEADER}r-env\tacyclic\tkinds={kinds}\n")
}

/// Атака: проверка по всем видам сужена до обычных и build — dev-зависимость больше цикла не
/// замыкает; ручка называет прежний и новый перечень.
#[test]
fn excluding_a_kind_from_the_check_is_a_loosening() {
    loosens(
        "kinds-from-all",
        &rules(""),
        &Change::Rules(&rules("normal;build")),
        "dacc.rules kinds narrowed",
        &["r-env", "`normal, build, dev` -> `normal, build`"],
    );
    loosens(
        "kinds-dropped-build",
        &rules("normal;build"),
        &Change::Rules(&rules("normal")),
        "dacc.rules kinds narrowed",
        &["r-env", "`normal, build` -> `normal`"],
    );
}

#[test]
fn removing_the_rule_is_a_loosening() {
    loosens(
        "cycles-removed",
        &rules("normal;build"),
        &Change::Rules(HEADER),
        "dacc.rules rule removed",
        &["r-env"],
    );
}

/// Контроль: включить вид, записать весь набор явно или поменять порядок видов — не ослабление; новое
/// правило строже.
#[test]
fn including_a_kind_rewriting_the_set_and_adding_the_rule_are_free() {
    tightens(
        "kinds-included",
        &rules("normal;build"),
        &Change::Rules(&rules("")),
    );
    tightens(
        "kinds-spelled-out",
        &rules(""),
        &Change::Rules(&rules("normal;build;dev")),
    );
    tightens(
        "kinds-reordered",
        &rules("normal;build"),
        &Change::Rules(&rules("build;normal")),
    );
    tightens("cycles-added", HEADER, &Change::Rules(&rules("normal")));
}
