//! Что в изменении меры ослабляет правило (ADR-2026-061, решение 68).
//!
//! Храповик правил ослабляется параметром меры, и ручку называет сама мера: знание о том, какое
//! направление изменения параметра мягче, живёт рядом с параметром, а не в калитке. Калитка
//! печатает названные ручки и требует трейлер `Dacc-Loosen`. Ужесточение — пустой ответ.
//!
//! Общие правила параметров, одинаковые для каждой меры:
//!
//! - число: больше — мягче;
//! - флаг ограничения области (`production_only`): включённый — мягче;
//! - область: область правила — там, где оно действует, и ослабляет правило то, что оно видит
//!   меньше кода. Снятый включающий шаблон и добавленное исключение — уже, мягче (ручка
//!   `scope narrowed`); расширение — добавленный включающий шаблон, снятое исключение — строже
//!   и ничего не стоит. Шаблоны сравниваются по тексту, вложение языка шаблонов не вычисляется:
//!   область, у которой что-то сужено, а что-то расширено (переписанный шаблон), несравнима и
//!   мягче консервативно (ручка `scope changed`). Чтобы расширить область, добавляют шаблон,
//!   сохраняя прежние, а не переписывают их;
//! - шаблон: не часть прежнего — мягче (короче или тот же шаблон строже или равен);
//! - вид меры сменился — мягче: параметры разных мер не сравниваются.
//!
//! Охват правила (`reach.rs`) сравнивается по тем же общим правилам: охват — там, где правило
//! действует, и мягче то, что видит меньше. Пустое значение значит «все», поэтому сужает и переход к
//! списку:
//!
//! - члены: убранное имя — уже (ручка `members narrowed` на каждое); из пустого списка (все члены) в
//!   названные — уже (одна ручка). Добавленное имя и пустой список вместо названных — шире, строже и
//!   ничего не стоят;
//! - область у мер без собственной области: те же ручки, что у области меры (`scope narrowed`,
//!   `scope changed`), а из пустой области (все файлы) в заданную — уже (одна ручка `scope narrowed`).
//!   Заданная область вместо пустой — шире и ничего не стоит. Область у мер с собственной областью —
//!   параметр меры, и её сравнивает мера;
//! - предел в байтах у `FileBytes` — число: больше — мягче;
//! - тестовые пути (`tests`): больше тестовых файлов — правило судит меньше производственного кода,
//!   то есть мягче; смотреть надо с другой стороны, чем на область. Добавленный шаблон (и переход от
//!   пустого поля к списку) — ручка `tests widened` на каждый шаблон; снятый шаблон и переход от
//!   списка к пустому полю — строже и ничего не стоят; снятый и добавленный вместе (переписанный
//!   шаблон) несравнимы — ручка `tests changed`, одна. Шаблоны сравниваются по тексту, язык
//!   шаблонов не сравнивается, и это то же сравнение, что у области (`scope_change`): включающие
//!   шаблоны, только добавленные, — шире.
//!
//! Только у `PatternInventory`: режим. Из `exact` в `ratchet-down` — мягче, потому что убыль
//! вхождений перестаёт быть ошибкой; обратный переход строже. Шаблон, область и флаг те же, что у
//! `ForbiddenPattern`. Закрепления лежат в `dacc.allow`, и их рост — прежняя ручка этого файла,
//! а не ручка меры: в режиме `exact` новое вхождение в инвентарь и есть рост числа.
//!
//! Только у `RequiredAttr`: атрибут. Направление его смены не доказывается — подчинения у атрибутов
//! нет (`attr.rs`), — поэтому любая смена токенов ослабляет; тот же атрибут в другой раскладке
//! пробелов не меняется. Запись известного долга корня — прежняя ручка `dacc.allow`.
//!
//! Только у `MarkerNear`:
//!
//! - окно: больше — мягче (пометка дальше от вхождения засчитывается);
//! - пометка: мягче любая смена, кроме одной, направление которой доказано. Пометка — подстрока
//!   текста комментария, поэтому новая пометка, содержащая прежнюю как подстроку, годится только
//!   комментариям, что годны и прежней, и строже или равна ей; строка пометки при этом та же, ведь
//!   в пометке нет перевода строки. Любая другая смена (другой текст, короче, другой регистр)
//!   сравнению не поддаётся и считается мягче.

use crate::build_scripts;
use crate::edges;
use crate::glob::{missing_from, scope_change, ScopeChange};
use crate::inventory::Mode;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::pattern::Pattern;
use crate::project::Rule;

/// Одна ослабленная ручка параметра меры.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loosening {
    /// Название ручки: `limit raised`, `scope narrowed`, …
    pub knob: &'static str,
    /// Что именно изменилось, коротко: `limit 500 -> 600`.
    pub detail: String,
}

fn knob(knob: &'static str, detail: String) -> Loosening {
    Loosening { knob, detail }
}

/// Рост числового параметра.
fn raised(name: &str, old: usize, new: usize) -> Option<Loosening> {
    (new > old).then(|| knob("limit raised", format!("{name} {old} -> {new}")))
}

/// Шаблон лексем изменён на тот, что ловит меньше (общее правило мер с шаблоном).
fn pattern_knob(old: &str, new: &str) -> Option<Loosening> {
    (!is_stricter_or_equal(new, old)).then(|| {
        knob(
            "pattern changed",
            format!("`{}` -> `{}`", shown(old), shown(new)),
        )
    })
}

/// Область правила — там, где оно действует, и мягче то, что видит меньше кода. Сужение (снятый
/// включающий шаблон, добавленное исключение) — по ручке `scope narrowed` на каждое; область, у
/// которой одно сужено, а другое расширено (переписанный шаблон), несравнима и ослабляет одной
/// ручкой `scope changed`. Расширение — ужесточение, пустой ответ.
fn scope_knobs(old: &[String], new: &[String]) -> Vec<Loosening> {
    match scope_change(old, new) {
        ScopeChange::NotNarrower => Vec::new(),
        ScopeChange::Narrower(details) => details
            .into_iter()
            .map(|detail| knob("scope narrowed", detail))
            .collect(),
        ScopeChange::Incomparable(details) => {
            vec![knob("scope changed", details.join(", "))]
        }
    }
}

/// `production_only` из false в true: тестовый код выпал из проверки.
fn production_only_knob(old: bool, new: bool) -> Option<Loosening> {
    (!old && new).then(|| knob("production_only enabled", "false -> true".to_owned()))
}

/// Ручки шаблона, области и `production_only` вместе, в порядке параметров: общая часть
/// `ForbiddenPattern` и `PatternInventory`, которые ловят одни и те же вхождения.
fn pattern_scope_knobs(
    old: (&str, &[String], bool),
    new: (&str, &[String], bool),
) -> Vec<Loosening> {
    let mut out: Vec<Loosening> = pattern_knob(old.0, new.0).into_iter().collect();
    out.extend(scope_knobs(old.1, new.1));
    out.extend(production_only_knob(old.2, new.2));
    out
}

/// Режим инвентаря изменён на более мягкий: из `exact` в `ratchet-down` убыль вхождений перестаёт
/// быть ошибкой. Обратный переход строже. Режим, который не разобрать, сравнению не поддаётся, и
/// его смена считается мягче.
fn mode_knob(old: &str, new: &str) -> Option<Loosening> {
    let relaxed = match (Mode::parse(old), Mode::parse(new)) {
        (Ok(old), Ok(new)) => old == Mode::Exact && new == Mode::RatchetDown,
        _ => old != new,
    };
    relaxed.then(|| knob("mode relaxed", format!("`{old}` -> `{new}`")))
}

/// Пометка изменена на ту, что не является расширением прежней: новая, содержащая прежнюю
/// подстрокой, принимает подмножество принимаемого прежней (см. описание выше).
fn marker_knob(old: &str, new: &str) -> Option<Loosening> {
    (!new.contains(old)).then(|| knob("marker changed", format!("`{old}` -> `{new}`")))
}

/// Атрибут изменён: токены другие. Подчинения у атрибутов нет, поэтому направление не доказать,
/// и любая смена — ослабление; та же последовательность токенов в другой раскладке — нет.
fn attr_knob(old: &str, new: &str) -> Option<Loosening> {
    let same = matches!(
        (Pattern::parse(old), Pattern::parse(new)),
        (Ok(old), Ok(new)) if old == new
    );
    (!same).then(|| {
        knob(
            "attr changed",
            format!("`{}` -> `{}`", shown(old), shown(new)),
        )
    })
}

impl MeasureBuf {
    /// Ручки, которые изменение этой меры в `newer` ослабляет; пусто — `newer` не мягче. Меры
    /// сравниваются как две версии одного правила: вид меры, сменившийся целиком, — одна ручка.
    pub fn loosened_by(&self, newer: &MeasureBuf) -> Vec<Loosening> {
        if self == newer {
            return Vec::new();
        }
        match (self, newer) {
            (
                MeasureOf::FileLines { limit, test_limit },
                MeasureOf::FileLines {
                    limit: new_limit,
                    test_limit: new_test_limit,
                },
            ) => [
                raised("limit", *limit, *new_limit),
                raised("test_limit", *test_limit, *new_test_limit),
            ]
            .into_iter()
            .flatten()
            .collect(),
            (MeasureOf::PubModCount { max }, MeasureOf::PubModCount { max: new_max }) => {
                raised("max", *max, *new_max).into_iter().collect()
            }
            (MeasureOf::FileBytes { limit }, MeasureOf::FileBytes { limit: new_limit }) => {
                raised("limit", *limit, *new_limit).into_iter().collect()
            }
            (
                MeasureOf::ForbiddenPattern {
                    pattern,
                    scope,
                    production_only,
                },
                MeasureOf::ForbiddenPattern {
                    pattern: new_pattern,
                    scope: new_scope,
                    production_only: new_production_only,
                },
            ) => pattern_scope_knobs(
                (pattern, scope, *production_only),
                (new_pattern, new_scope, *new_production_only),
            ),
            (
                MeasureOf::BannedEdges {
                    from, to, kinds, ..
                },
                MeasureOf::BannedEdges {
                    from: new_from,
                    to: new_to,
                    kinds: new_kinds,
                    ..
                },
            ) => edges::loosenings((from, to, kinds), (new_from, new_to, new_kinds)),
            (
                MeasureOf::BuildScripts { allowed },
                MeasureOf::BuildScripts {
                    allowed: new_allowed,
                },
            ) => build_scripts::widened(allowed, new_allowed),
            (MeasureOf::Acyclic { kinds }, MeasureOf::Acyclic { kinds: new_kinds }) => {
                edges::narrowed(kinds, new_kinds).into_iter().collect()
            }
            (
                MeasureOf::PatternInventory {
                    pattern,
                    scope,
                    production_only,
                    mode,
                },
                MeasureOf::PatternInventory {
                    pattern: new_pattern,
                    scope: new_scope,
                    production_only: new_production_only,
                    mode: new_mode,
                },
            ) => {
                let mut out = pattern_scope_knobs(
                    (pattern, scope, *production_only),
                    (new_pattern, new_scope, *new_production_only),
                );
                out.extend(mode_knob(mode, new_mode));
                out
            }
            (
                MeasureOf::MarkerNear {
                    pattern,
                    marker,
                    window,
                    scope,
                    production_only,
                },
                MeasureOf::MarkerNear {
                    pattern: new_pattern,
                    marker: new_marker,
                    window: new_window,
                    scope: new_scope,
                    production_only: new_production_only,
                },
            ) => {
                let mut out: Vec<Loosening> =
                    pattern_knob(pattern, new_pattern).into_iter().collect();
                out.extend(marker_knob(marker, new_marker));
                out.extend(
                    (new_window > window).then(|| {
                        knob("window widened", format!("window {window} -> {new_window}"))
                    }),
                );
                out.extend(scope_knobs(scope, new_scope));
                out.extend(production_only_knob(*production_only, *new_production_only));
                out
            }
            (MeasureOf::RequiredAttr { attr }, MeasureOf::RequiredAttr { attr: new_attr }) => {
                attr_knob(attr, new_attr).into_iter().collect()
            }
            // Меры без параметров равны сами себе (отсёк `==` выше), а разные виды не сравниваются.
            (old, new) => vec![knob(
                "measure changed",
                format!("{} -> {}", old.kind(), new.kind()),
            )],
        }
    }
}

/// Имена или шаблоны в обратных кавычках через запятую.
fn listed(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("`{item}`")).collect();
    quoted.join(", ")
}

/// Члены, в которых правило действует, — там оно и судит, и мягче то, что судит меньше крейтов.
/// Убранное имя — ручка `members narrowed` на каждое; из пустого списка (все члены) в названные —
/// одна ручка. Добавленное имя и пустой список вместо названных расширяют охват — ужесточение,
/// пустой ответ. Члены сравниваются точно, поэтому «несравнимого» исхода здесь нет.
fn members_knobs(old: &[String], new: &[String]) -> Vec<Loosening> {
    if new.is_empty() {
        return Vec::new();
    }
    if old.is_empty() {
        return vec![knob(
            "members narrowed",
            format!("every member -> {}", listed(new)),
        )];
    }
    old.iter()
        .filter(|name| !new.contains(name))
        .map(|name| knob("members narrowed", format!("removed `{name}`")))
        .collect()
}

/// Область охвата у меры без собственной области; пустая область — все файлы. Из пустой в заданную —
/// уже; из заданной в пустую — шире, пустой ответ; две заданные сравнивает `scope_knobs`.
fn reach_scope_knobs(old: &[String], new: &[String]) -> Vec<Loosening> {
    match (old.is_empty(), new.is_empty()) {
        (_, true) => Vec::new(),
        (true, false) => vec![knob(
            "scope narrowed",
            format!("every file -> {}", listed(new)),
        )],
        (false, false) => scope_knobs(old, new),
    }
}

/// Тестовые пути правила: больше тестовых файлов — правило судит меньше производственного кода,
/// то есть мягче. Сравнение то же, что у области, с обратным смыслом: у области шире — строже, у
/// тестовых путей — мягче. Добавленные шаблоны при прежних — по ручке `tests widened` на каждый;
/// снятые — строже, пустой ответ; снятый вместе с добавленным (переписанный шаблон) несравним и
/// ослабляет одной ручкой `tests changed`. Поле без исключений: `!` в нём отказ проверки правила.
fn tests_knobs(old: &[String], new: &[String]) -> Vec<Loosening> {
    match scope_change(old, new) {
        ScopeChange::NotNarrower => missing_from(new, old, "added")
            .into_iter()
            .map(|detail| knob("tests widened", detail))
            .collect(),
        ScopeChange::Narrower(_) => Vec::new(),
        ScopeChange::Incomparable(details) => {
            vec![knob("tests changed", details.join(", "))]
        }
    }
}

impl Rule {
    /// Ручки, которые изменение этого правила в `newer` ослабляет: ручки меры, затем члены, затем
    /// область охвата, затем тестовые пути. Пусто — `newer` не мягче.
    pub fn loosened_by(&self, newer: &Rule) -> Vec<Loosening> {
        let mut out = self.measure.loosened_by(&newer.measure);
        out.extend(members_knobs(&self.members, &newer.members));
        out.extend(reach_scope_knobs(&self.scope, &newer.scope));
        out.extend(tests_knobs(&self.tests, &newer.tests));
        out
    }
}

/// Новый шаблон — непрерывная часть прежнего, значит, ловит всё, что ловил прежний. Шаблон,
/// который не разобрать, строже не считается.
fn is_stricter_or_equal(new: &str, old: &str) -> bool {
    match (Pattern::parse(new), Pattern::parse(old)) {
        (Ok(new), Ok(old)) => new.is_part_of(&old),
        _ => false,
    }
}

/// Шаблон в каноническом виде для сообщения; не разбираемый показывается как есть.
fn shown(pattern: &str) -> String {
    Pattern::parse(pattern).map_or_else(|_| pattern.to_owned(), |p| p.display())
}
