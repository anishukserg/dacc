//! Тесты параметров меры в проекции: типы значений, экранирование, строгий разбор, схема.

use crate::params::{MeasureSchema, Ty, Value, SCHEMA};

fn schema(kind: &str) -> &'static MeasureSchema {
    MeasureSchema::by_kind(kind).unwrap_or_else(|| panic!("no schema for {kind}"))
}

fn text(s: &str) -> Value {
    Value::Text(s.to_owned())
}

fn list(items: &[&str]) -> Value {
    Value::List(items.iter().map(|s| (*s).to_owned()).collect())
}

// --- схема: единственное описание параметров ---

#[test]
fn the_schema_names_every_kind_once_with_its_parameters() {
    let kinds: Vec<&str> = SCHEMA.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        [
            "file-lines",
            "no-mod-rs",
            "no-part-files",
            "test-locality",
            "pub-mod-count",
            "forbidden-pattern",
            "marker-near",
            "required-attr",
            "pattern-inventory",
            "lints-inherited",
            "banned-edges",
            "acyclic",
            "build-scripts",
            "file-bytes",
            "no-numbered-parts"
        ]
    );
    // Инвентарь вхождений: параметры те же типы, что у запрещённого шаблона, и режим текстом.
    let inventory = schema("pattern-inventory");
    assert_eq!(inventory.variant, "PatternInventory");
    let params: Vec<(&str, Ty)> = inventory.params.iter().map(|p| (p.name, p.ty)).collect();
    assert_eq!(
        params,
        [
            ("pattern", Ty::Text),
            ("scope", Ty::List),
            ("production_only", Ty::Flag),
            ("mode", Ty::Text)
        ]
    );
    let marker = schema("marker-near");
    assert_eq!(marker.variant, "MarkerNear");
    let params: Vec<(&str, Ty)> = marker.params.iter().map(|p| (p.name, p.ty)).collect();
    assert_eq!(
        params,
        [
            ("pattern", Ty::Text),
            ("marker", Ty::Text),
            ("window", Ty::Count),
            ("scope", Ty::List),
            ("production_only", Ty::Flag)
        ]
    );
    let forbidden = schema("forbidden-pattern");
    assert_eq!(forbidden.variant, "ForbiddenPattern");
    let params: Vec<(&str, Ty)> = forbidden.params.iter().map(|p| (p.name, p.ty)).collect();
    assert_eq!(
        params,
        [
            ("pattern", Ty::Text),
            ("scope", Ty::List),
            ("production_only", Ty::Flag)
        ]
    );
    assert_eq!(
        MeasureSchema::by_variant("FileLines").map(|s| s.kind),
        Some("file-lines")
    );
    assert!(MeasureSchema::by_variant("Made").is_none());
    assert!(MeasureSchema::by_kind("made").is_none());
}

// --- вывод ---

#[test]
fn values_render_in_schema_order_with_one_canonical_spelling() {
    let s = schema("forbidden-pattern");
    let values = [
        text("std::env::var"),
        list(&["src/**", "!src/gen/**"]),
        Value::Flag(true),
    ];
    assert_eq!(
        s.render(&values),
        "pattern=std::env::var,scope=src/**;!src/gen/**,production_only=true"
    );
    assert_eq!(
        schema("file-lines").render(&[Value::Num(500), Value::Num(1000)]),
        "limit=500,test_limit=1000"
    );
    assert_eq!(schema("no-mod-rs").render(&[]), "");
}

#[test]
fn tabs_newlines_and_delimiters_in_text_are_escaped() {
    let s = schema("forbidden-pattern");
    let values = [
        text("a\tb\nc\rd,e;f\\g=h"),
        list(&["x,y", "z;w", "t\tn\n"]),
        Value::Flag(false),
    ];
    let line = s.render(&values);
    assert_eq!(
        line,
        "pattern=a\\tb\\nc\\rd\\,e\\;f\\\\g=h,scope=x\\,y;z\\;w;t\\tn\\n,production_only=false"
    );
    // Строка проекции остаётся строкой TSV: ни табуляции, ни перевода строки.
    assert!(!line.contains(['\t', '\n', '\r']), "{line:?}");
    assert_eq!(s.parse(&line), Ok(values.to_vec()));
}

// --- разбор: строго и в любом порядке ключей ---

#[test]
fn parsing_accepts_any_key_order_and_returns_schema_order() {
    let s = schema("forbidden-pattern");
    let parsed = s
        .parse("production_only=true,scope=src/**,pattern=Rc")
        .expect("parses");
    assert_eq!(parsed, [text("Rc"), list(&["src/**"]), Value::Flag(true)]);
}

#[test]
fn values_may_hold_equals_signs_and_escaped_commas() {
    let s = schema("forbidden-pattern");
    let parsed = s
        .parse("pattern=a==b\\,c,scope=src/**,production_only=false")
        .expect("parses");
    assert_eq!(parsed[0], text("a==b,c"));
}

#[test]
fn malformed_parameters_are_refused_with_a_reason() {
    let s = schema("forbidden-pattern");
    let ok = "pattern=Rc,scope=src/**,production_only=true";
    assert!(s.parse(ok).is_ok());
    for (params, reason) in [
        ("", "not `key=value`"),
        ("pattern=Rc", "missing parameter"),
        (
            "pattern=Rc,scope=src/**",
            "missing parameter `production_only`",
        ),
        (
            "pattern=Rc,pattern=Rc,scope=src/**,production_only=true",
            "duplicate parameter",
        ),
        (
            "pattern=Rc,scope=src/**,production_only=true,extra=1",
            "unknown parameter `extra`",
        ),
        (
            "pattern=Rc,scope=src/**,production_only=yes",
            "`true` or `false`",
        ),
        (
            "pattern=Rc,scope=src/**,production_only=True",
            "`true` or `false`",
        ),
        (
            "pattern=Rc,scope=src/**,production_only=1",
            "`true` or `false`",
        ),
        (
            "pattern=Rc,scope=src/**,production_only=",
            "`true` or `false`",
        ),
        (
            "pattern=a\\xb,scope=src/**,production_only=true",
            "unknown escape",
        ),
        (
            "pattern=ab\\,scope=src/**,production_only=true",
            "missing parameter",
        ),
        (
            "pattern=Rc,scope=src/**;,production_only=true",
            "empty element",
        ),
        (
            "pattern=Rc,scope=;src/**,production_only=true",
            "empty element",
        ),
        (
            "pattern=Rc,scope=src/**\\,production_only=true",
            "missing parameter",
        ),
        (
            "pattern=Rc\\,scope=src/**,production_only=true",
            "missing parameter",
        ),
        ("production_only=true,scope=src/**,pattern=Rc\\", "dangling"),
    ] {
        let err = s.parse(params).expect_err(params);
        assert!(err.contains(reason), "{params:?}: {err}");
    }
}

#[test]
fn numbers_stay_canonical_and_measures_without_parameters_take_none() {
    let lines = schema("file-lines");
    assert_eq!(
        lines.parse("limit=5,test_limit=7"),
        Ok(vec![Value::Num(5), Value::Num(7)])
    );
    for params in [
        "limit=05,test_limit=1",
        "limit=+5,test_limit=1",
        "limit=,test_limit=1",
        "limit=x,test_limit=1",
    ] {
        assert!(
            lines
                .parse(params)
                .expect_err(params)
                .contains("canonical number"),
            "{params}"
        );
    }
    assert_eq!(schema("no-mod-rs").parse(""), Ok(Vec::new()));
    assert!(schema("no-mod-rs")
        .parse("max=1")
        .expect_err("params")
        .contains("unexpected parameters"));
}

/// Число, у которого ноль — значение, пишется и читается так же, как предел: различие только в
/// записи реестра, где ноль предела отвергается (`dacc-scan`).
#[test]
fn a_count_is_written_like_a_limit_and_zero_is_a_value() {
    let marker = schema("marker-near");
    let values = [
        text("unsafe {"),
        text("SAFETY:"),
        Value::Num(0),
        list(&["src/**"]),
        Value::Flag(true),
    ];
    let line = marker.render(&values);
    assert_eq!(
        line,
        "pattern=unsafe {,marker=SAFETY:,window=0,scope=src/**,production_only=true"
    );
    assert_eq!(marker.parse(&line), Ok(values.to_vec()));
    for params in [
        "pattern=Rc,marker=X,window=00,scope=src/**,production_only=true",
        "pattern=Rc,marker=X,window=-1,scope=src/**,production_only=true",
        "pattern=Rc,marker=X,window=,scope=src/**,production_only=true",
    ] {
        assert!(
            marker
                .parse(params)
                .expect_err(params)
                .contains("canonical number"),
            "{params}"
        );
    }
}

#[test]
fn an_empty_list_renders_empty_and_parses_back_empty() {
    let s = schema("forbidden-pattern");
    let values = [text("Rc"), list(&[]), Value::Flag(true)];
    let line = s.render(&values);
    assert_eq!(line, "pattern=Rc,scope=,production_only=true");
    assert_eq!(s.parse(&line), Ok(values.to_vec()));
}
