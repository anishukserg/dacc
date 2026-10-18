//! Тесты меры `PatternInventory`: режим, разбор параметров проекции и отказы с именем параметра
//! (работа w-rule-pattern-inventory). Вердикт на крейтах-фикстурах — в `tests/pattern_inventory.rs`.

use crate::inventory::Mode;
use crate::{Measure, MeasureBuf};

const PARAMS: &str = "pattern=unsafe {,scope=src/**,production_only=true,mode=exact";

fn parse(params: &str) -> Result<MeasureBuf, String> {
    MeasureBuf::parse("pattern-inventory", params)
}

#[test]
fn the_mode_has_two_spellings() {
    assert_eq!(Mode::parse("exact"), Ok(Mode::Exact));
    assert_eq!(Mode::parse("ratchet-down"), Ok(Mode::RatchetDown));
}

/// Другая запись режима — отказ, который называет обе допустимые: опечатка не выбирает режим
/// молча.
#[test]
fn any_other_spelling_of_the_mode_is_refused_naming_the_two() {
    for text in [
        "Exact",
        "EXACT",
        "ratchet_down",
        "ratchet down",
        "RatchetDown",
        "ratchet",
        "down",
        "",
        " exact",
        "exact ",
        "exact\n",
    ] {
        let error = Mode::parse(text).expect_err(text);
        assert!(
            error.contains("`exact`") && error.contains("`ratchet-down`"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn the_projection_parses_into_the_measure_and_renders_back() {
    let measure = parse(PARAMS).expect("valid parameters");
    assert_eq!(
        measure,
        MeasureBuf::PatternInventory {
            pattern: "unsafe {".to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: true,
            mode: "exact".to_owned(),
        }
    );
    assert_eq!(measure.params(), PARAMS);
    assert_eq!(measure.kind(), "pattern-inventory");
    // Порядок ключей в тексте любой; вывод — порядок схемы.
    let shuffled =
        "mode=ratchet-down,production_only=false,scope=src/**;!src/gen/**,pattern=.unwrap(";
    assert_eq!(
        parse(shuffled).map(|m| m.params()),
        Ok(
            "pattern=.unwrap(,scope=src/**;!src/gen/**,production_only=false,mode=ratchet-down"
                .to_owned()
        )
    );
}

/// Запись реестра строится в `const`, остаётся `Copy` и проходит тот же путь проекции.
#[test]
fn the_registry_form_is_const_and_copy() {
    const M: Measure = Measure::PatternInventory {
        pattern: "unsafe {",
        scope: &["src/**"],
        production_only: true,
        mode: "exact",
    };
    const KIND: &str = M.kind();
    assert_eq!(KIND, "pattern-inventory");
    let copy = M;
    assert_eq!(copy.params(), PARAMS);
    assert_eq!(M.to_buf(), parse(PARAMS));
    assert_eq!(M.scope(), Some(vec!["src/**"]));
}

/// Негодный параметр называет себя: режим, шаблон и область — отказ при разборе, а не при
/// проверке крейта.
#[test]
fn a_bad_parameter_is_refused_with_its_name() {
    for (params, reason) in [
        (
            "pattern=unsafe {,scope=src/**,production_only=true,mode=Exact",
            "parameter `mode`",
        ),
        (
            "pattern=unsafe {,scope=src/**,production_only=true,mode=",
            "parameter `mode`",
        ),
        (
            "pattern=,scope=src/**,production_only=true,mode=exact",
            "parameter `pattern`",
        ),
        (
            "pattern=\"open,scope=src/**,production_only=true,mode=exact",
            "parameter `pattern`",
        ),
        (
            "pattern=unsafe {,scope=,production_only=true,mode=exact",
            "parameter `scope`",
        ),
        (
            "pattern=unsafe {,scope=!src/**,production_only=true,mode=exact",
            "parameter `scope`",
        ),
        (
            "pattern=unsafe {,scope=src/**,production_only=true",
            "missing parameter `mode`",
        ),
        (
            "scope=src/**,production_only=true,mode=exact",
            "missing parameter `pattern`",
        ),
        (
            "pattern=unsafe {,scope=src/**,production_only=true,mode=exact,mode=exact",
            "duplicate parameter `mode`",
        ),
        (
            "pattern=unsafe {,scope=src/**,production_only=yes,mode=exact",
            "not `true` or `false`",
        ),
        (
            "pattern=unsafe {,scope=src/**,production_only=true,mode=exact,pins=1",
            "unknown parameter `pins`",
        ),
    ] {
        let error = parse(params).expect_err(params);
        assert!(error.contains(reason), "{params}: {error}");
    }
}

/// Закрепления живут не в проекции правил, а в `dacc.allow` члена: пути в них от каталога члена,
/// а `dacc.rules` общий для всех членов. У меры только четыре параметра.
#[test]
fn the_projection_carries_no_inventory_only_the_four_parameters() {
    let schema = crate::MeasureSchema::by_kind("pattern-inventory").expect("a schema row");
    let names: Vec<&str> = schema.params.iter().map(|p| p.name).collect();
    assert_eq!(names, ["pattern", "scope", "production_only", "mode"]);
}
