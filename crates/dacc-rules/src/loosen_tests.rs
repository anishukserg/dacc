//! Тесты `loosened_by`: что в изменении меры ослабляет правило, а что только ужесточает.

use crate::MeasureBuf;

fn measure(kind: &str, params: &str) -> MeasureBuf {
    MeasureBuf::parse(kind, params).unwrap_or_else(|e| panic!("{kind} {params}: {e}"))
}

fn forbidden(pattern: &str, scope: &str, production_only: bool) -> MeasureBuf {
    measure(
        "forbidden-pattern",
        &format!("pattern={pattern},scope={scope},production_only={production_only}"),
    )
}

/// Названные ручки как пары «ручка: подробность».
fn knobs(old: &MeasureBuf, new: &MeasureBuf) -> Vec<String> {
    old.loosened_by(new)
        .into_iter()
        .map(|l| format!("{}: {}", l.knob, l.detail))
        .collect()
}

#[test]
fn a_raised_number_is_a_loosening_and_a_lowered_one_is_not() {
    let old = measure("file-lines", "limit=500,test_limit=1000");
    assert_eq!(
        knobs(&old, &measure("file-lines", "limit=600,test_limit=1000")),
        ["limit raised: limit 500 -> 600"]
    );
    assert_eq!(
        knobs(&old, &measure("file-lines", "limit=600,test_limit=1200")),
        [
            "limit raised: limit 500 -> 600",
            "limit raised: test_limit 1000 -> 1200"
        ]
    );
    assert!(knobs(&old, &measure("file-lines", "limit=400,test_limit=1000")).is_empty());
    assert!(knobs(&old, &old).is_empty());
    assert_eq!(
        knobs(
            &measure("pub-mod-count", "max=22"),
            &measure("pub-mod-count", "max=23")
        ),
        ["limit raised: max 22 -> 23"]
    );
}

#[test]
fn a_change_of_kind_is_a_loosening() {
    assert_eq!(
        knobs(
            &measure("file-lines", "limit=5,test_limit=5"),
            &measure("no-mod-rs", "")
        ),
        ["measure changed: file-lines -> no-mod-rs"]
    );
    assert!(knobs(&measure("no-mod-rs", ""), &measure("no-mod-rs", "")).is_empty());
}

#[test]
fn a_pattern_that_is_not_a_part_of_the_old_one_is_a_loosening() {
    let old = forbidden("std::env::var", "src/**", true);
    assert_eq!(
        knobs(&old, &forbidden("std::env::var_os", "src/**", true)),
        ["pattern changed: `std::env::var` -> `std::env::var_os`"]
    );
    assert_eq!(
        knobs(&old, &forbidden("std::env::var::x", "src/**", true)),
        ["pattern changed: `std::env::var` -> `std::env::var::x`"]
    );
    // Короче или то же самое — строже или равно.
    for stricter in ["env::var", "std::env", "var", "std :: env :: var"] {
        assert!(
            knobs(&old, &forbidden(stricter, "src/**", true)).is_empty(),
            "{stricter}"
        );
    }
}

#[test]
fn a_narrower_scope_is_a_loosening_and_a_wider_one_is_not() {
    // Область правила — там, где оно действует: меньше кода под правилом — мягче (решение 68).
    let old = forbidden("Rc", "src/query/**;!src/query/gen/**", true);
    assert_eq!(
        knobs(
            &old,
            &forbidden("Rc", "src/query/**;!src/query/gen/**;!src/query/x/**", true)
        ),
        ["scope narrowed: added the exclusion `src/query/x/**`"]
    );
    let two = forbidden("Rc", "src/a/**;src/b/**", true);
    assert_eq!(
        knobs(&two, &forbidden("Rc", "src/a/**", true)),
        ["scope narrowed: removed `src/b/**`"]
    );
    // Добавленный включающий шаблон и снятое исключение — шире: строже, пустой ответ.
    assert!(knobs(
        &old,
        &forbidden("Rc", "src/query/**;src/engine/**;!src/query/gen/**", true)
    )
    .is_empty());
    assert!(knobs(&old, &forbidden("Rc", "src/query/**", true)).is_empty());
    // Переписанный шаблон сравнению не поддаётся, даже когда он на деле шире: ослабляет.
    assert_eq!(
        knobs(
            &old,
            &forbidden("Rc", "src/query/exec/**;!src/query/gen/**", true)
        ),
        ["scope changed: removed `src/query/**`, added `src/query/exec/**`"]
    );
    assert_eq!(
        knobs(&old, &forbidden("Rc", "src/**;!src/query/gen/**", true)),
        ["scope changed: removed `src/query/**`, added `src/**`"]
    );
}

#[test]
fn turning_production_only_on_is_a_loosening_and_turning_it_off_is_not() {
    let strict = forbidden("Rc", "src/**", false);
    let lax = forbidden("Rc", "src/**", true);
    assert_eq!(
        knobs(&strict, &lax),
        ["production_only enabled: false -> true"]
    );
    assert!(knobs(&lax, &strict).is_empty());
}

#[test]
fn every_loosened_parameter_is_named_in_one_call() {
    let old = forbidden("std::env::var", "src/query/**;src/engine/**", false);
    let new = forbidden("env_var", "src/query/**", true);
    let names: Vec<String> = old
        .loosened_by(&new)
        .into_iter()
        .map(|l| l.knob.to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "pattern changed",
            "scope narrowed",
            "production_only enabled"
        ]
    );
}

// --- MarkerNear: окно, пометка, шаблон, область и флаг (работа w-rule-marker-near) ---

fn marker_near(
    pattern: &str,
    marker: &str,
    window: usize,
    scope: &str,
    production_only: bool,
) -> MeasureBuf {
    measure(
        "marker-near",
        &format!(
            "pattern={pattern},marker={marker},window={window},scope={scope},production_only={production_only}"
        ),
    )
}

fn safety(marker: &str, window: usize) -> MeasureBuf {
    marker_near("unsafe {", marker, window, "src/**", true)
}

#[test]
fn a_wider_window_is_a_loosening_and_a_narrower_one_is_not() {
    let old = safety("SAFETY:", 2);
    assert_eq!(
        knobs(&old, &safety("SAFETY:", 5)),
        ["window widened: window 2 -> 5"]
    );
    assert_eq!(
        knobs(&old, &safety("SAFETY:", 3)),
        ["window widened: window 2 -> 3"]
    );
    assert!(knobs(&old, &safety("SAFETY:", 1)).is_empty());
    assert!(knobs(&old, &safety("SAFETY:", 0)).is_empty());
    assert!(knobs(&old, &old).is_empty());
}

#[test]
fn a_marker_that_is_not_an_extension_of_the_old_one_is_a_loosening() {
    let old = safety("SAFETY:", 2);
    // Другой текст, короче, другой регистр, сдвиг: комментарий, годный новой пометке, старой
    // может не нести.
    for (new, shown) in [
        ("JUSTIFIED:", "`SAFETY:` -> `JUSTIFIED:`"),
        ("SAFETY", "`SAFETY:` -> `SAFETY`"),
        ("safety:", "`SAFETY:` -> `safety:`"),
        ("AFETY:", "`SAFETY:` -> `AFETY:`"),
    ] {
        assert_eq!(
            knobs(&old, &safety(new, 2)),
            [format!("marker changed: {shown}")],
            "{new}"
        );
    }
    // Пометка, содержащая прежнюю, годна лишь тем комментариям, что годны и прежней: строже.
    for stricter in [
        "SAFETY: invariant",
        "SAFETY::",
        "x SAFETY: y",
        "SAFETY:SAFETY:",
    ] {
        assert!(knobs(&old, &safety(stricter, 2)).is_empty(), "{stricter}");
    }
}

/// Направление смены пометки доказано, а не угадано: пометка, не вызывающая ручку, принимает
/// только комментарии, которые принимала прежняя. Сверка с перебором на малом алфавите.
#[test]
fn a_marker_change_without_a_knob_never_accepts_more_comments() {
    const MARKERS: [&str; 7] = ["a", "b", "aa", "ab", "ba", "bb", "aba"];
    let mut texts = vec![String::new()];
    for _ in 0..5 {
        let longer: Vec<String> = texts
            .iter()
            .flat_map(|t| ['a', 'b', ' '].map(|c| format!("{t}{c}")))
            .collect();
        texts.extend(longer);
        texts.sort();
        texts.dedup();
    }
    for old in MARKERS {
        for new in MARKERS {
            if !knobs(&safety(old, 2), &safety(new, 2)).is_empty() {
                continue;
            }
            for text in &texts {
                assert!(
                    !text.contains(new) || text.contains(old),
                    "`{old}` -> `{new}` has no knob but accepts `{text}`"
                );
            }
        }
    }
    // Контроль перебора: смена без ручки есть, и ручка есть там, где принято бы больше.
    assert!(knobs(&safety("a", 2), &safety("ab", 2)).is_empty());
    assert!(!knobs(&safety("ab", 2), &safety("a", 2)).is_empty());
}

#[test]
fn the_pattern_of_a_marker_rule_follows_the_forbidden_pattern_rule() {
    let old = safety("SAFETY:", 2);
    let with = |pattern: &str| marker_near(pattern, "SAFETY:", 2, "src/**", true);
    assert_eq!(
        knobs(&old, &with("unsafe fn")),
        ["pattern changed: `unsafe{` -> `unsafe fn`"]
    );
    assert_eq!(
        knobs(&old, &with("unsafe {}")),
        ["pattern changed: `unsafe{` -> `unsafe{}`"]
    );
    // Короче или то же самое — ловит не меньше.
    for stricter in ["unsafe", "unsafe{", "{", "unsafe  {"] {
        assert!(knobs(&old, &with(stricter)).is_empty(), "{stricter}");
    }
}

#[test]
fn the_scope_and_the_flag_of_a_marker_rule_follow_the_forbidden_pattern_rule() {
    let old = marker_near(
        "unsafe {",
        "SAFETY:",
        2,
        "src/ffi/**;!src/ffi/gen/**",
        false,
    );
    let with = |scope: &str, production_only: bool| {
        marker_near("unsafe {", "SAFETY:", 2, scope, production_only)
    };
    assert!(knobs(&old, &with("src/ffi/**;src/io/**;!src/ffi/gen/**", false)).is_empty());
    assert!(knobs(&old, &with("src/ffi/**", false)).is_empty());
    assert_eq!(
        knobs(
            &old,
            &with("src/ffi/**;!src/ffi/gen/**;!src/ffi/old/**", false)
        ),
        ["scope narrowed: added the exclusion `src/ffi/old/**`"]
    );
    assert_eq!(
        knobs(&old, &with("src/ffi/a.rs;!src/ffi/gen/**", false)),
        ["scope changed: removed `src/ffi/**`, added `src/ffi/a.rs`"]
    );
    assert_eq!(
        knobs(&old, &with("src/ffi/**;!src/ffi/gen/**", true)),
        ["production_only enabled: false -> true"]
    );
    assert!(knobs(&with("src/ffi/**", true), &with("src/ffi/**", false)).is_empty());
}

#[test]
fn every_loosened_parameter_of_a_marker_rule_is_named_in_schema_order() {
    let old = marker_near("unsafe {", "SAFETY:", 2, "src/ffi/**;src/io/**", false);
    let new = marker_near("unsafe fn", "JUSTIFIED:", 4, "src/ffi/**", true);
    let names: Vec<&str> = old.loosened_by(&new).into_iter().map(|l| l.knob).collect();
    assert_eq!(
        names,
        [
            "pattern changed",
            "marker changed",
            "window widened",
            "scope narrowed",
            "production_only enabled"
        ]
    );
}

#[test]
fn a_marker_rule_and_a_forbidden_rule_are_different_measures() {
    let marker = safety("SAFETY:", 2);
    let forbidden = forbidden("unsafe {", "src/**", true);
    assert_eq!(
        knobs(&forbidden, &marker),
        ["measure changed: forbidden-pattern -> marker-near"]
    );
    assert_eq!(
        knobs(&marker, &forbidden),
        ["measure changed: marker-near -> forbidden-pattern"]
    );
}

// --- PatternInventory: режим, шаблон, область и флаг (работа w-rule-pattern-inventory) ---

fn inventory(pattern: &str, scope: &str, production_only: bool, mode: &str) -> MeasureBuf {
    measure(
        "pattern-inventory",
        &format!("pattern={pattern},scope={scope},production_only={production_only},mode={mode}"),
    )
}

fn unsafe_sites(mode: &str) -> MeasureBuf {
    inventory("unsafe {", "src/ffi/**;!src/ffi/gen/**", true, mode)
}

/// Режим мягче, когда вхождений может быть меньше закреплённого без ошибки: `exact` в
/// `ratchet-down` ослабляет, обратный переход ужесточает.
#[test]
fn relaxing_exact_to_ratchet_down_is_a_loosening_and_the_reverse_is_not() {
    assert_eq!(
        knobs(&unsafe_sites("exact"), &unsafe_sites("ratchet-down")),
        ["mode relaxed: `exact` -> `ratchet-down`"]
    );
    assert!(knobs(&unsafe_sites("ratchet-down"), &unsafe_sites("exact")).is_empty());
    assert!(knobs(&unsafe_sites("exact"), &unsafe_sites("exact")).is_empty());
    assert!(knobs(&unsafe_sites("ratchet-down"), &unsafe_sites("ratchet-down")).is_empty());
}

/// Шаблон, область и флаг подчиняются тем же правилам, что у `ForbiddenPattern`: инвентарь
/// вхождений ловит ровно то, что ловит шаблон в области.
#[test]
fn pattern_scope_and_flag_follow_the_common_rules() {
    let old = unsafe_sites("exact");
    let with = |pattern: &str, scope: &str| inventory(pattern, scope, true, "exact");
    let scope = "src/ffi/**;!src/ffi/gen/**";
    assert_eq!(
        knobs(&old, &with("unsafe fn", scope)),
        ["pattern changed: `unsafe{` -> `unsafe fn`"]
    );
    // Короче — ловит больше: строже.
    assert!(knobs(&old, &with("unsafe", scope)).is_empty());
    // Область шире — строже, уже — мягче (решение 68).
    assert!(knobs(
        &old,
        &with("unsafe {", "src/ffi/**;src/io/**;!src/ffi/gen/**")
    )
    .is_empty());
    assert!(knobs(&old, &with("unsafe {", "src/ffi/**")).is_empty());
    assert_eq!(
        knobs(
            &old,
            &with("unsafe {", "src/ffi/**;!src/ffi/gen/**;!src/ffi/old/**")
        ),
        ["scope narrowed: added the exclusion `src/ffi/old/**`"]
    );
    assert_eq!(
        knobs(&old, &with("unsafe {", "src/io/**;!src/ffi/gen/**")),
        ["scope changed: removed `src/ffi/**`, added `src/io/**`"]
    );
    let strict = inventory("unsafe {", "src/ffi/**", false, "exact");
    let lax = inventory("unsafe {", "src/ffi/**", true, "exact");
    assert_eq!(
        knobs(&strict, &lax),
        ["production_only enabled: false -> true"]
    );
    assert!(knobs(&lax, &strict).is_empty());
}

#[test]
fn every_loosened_parameter_of_an_inventory_rule_is_named_in_schema_order() {
    let old = inventory("unsafe {", "src/ffi/**;src/io/**", false, "exact");
    let new = inventory("unsafe fn", "src/ffi/**", true, "ratchet-down");
    let names: Vec<&str> = old.loosened_by(&new).into_iter().map(|l| l.knob).collect();
    assert_eq!(
        names,
        [
            "pattern changed",
            "scope narrowed",
            "production_only enabled",
            "mode relaxed"
        ]
    );
}

/// Инвентарь и запрет шаблона — разные меры: смена вида в любую сторону ослабляет, потому что
/// параметры разных мер не сравниваются.
#[test]
fn an_inventory_rule_and_a_forbidden_rule_are_different_measures() {
    let inventory = unsafe_sites("exact");
    let forbidden = forbidden("unsafe {", "src/ffi/**;!src/ffi/gen/**", true);
    assert_eq!(
        knobs(&forbidden, &inventory),
        ["measure changed: forbidden-pattern -> pattern-inventory"]
    );
    assert_eq!(
        knobs(&inventory, &forbidden),
        ["measure changed: pattern-inventory -> forbidden-pattern"]
    );
}

/// Мера графа без параметров (решение 68): равная себе не ослабляет, а смена вида — ручка в обе
/// стороны. Исчезновение правила и запись долга — прежние ручки `dacc.rules` и `dacc.allow`.
#[test]
fn a_graph_measure_has_no_parameter_and_a_change_of_kind_is_a_loosening() {
    let graph = measure("lints-inherited", "");
    assert!(knobs(&graph, &graph).is_empty());
    assert_eq!(
        knobs(&graph, &measure("no-mod-rs", "")),
        ["measure changed: lints-inherited -> no-mod-rs"]
    );
    assert_eq!(
        knobs(&measure("no-mod-rs", ""), &graph),
        ["measure changed: no-mod-rs -> lints-inherited"]
    );
}
