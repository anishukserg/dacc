//! Альтернативы шаблона на крейтах-фикстурах (решение 70, работа w-pattern-alternation): варианты
//! через `|` в мерах `ForbiddenPattern`, `MarkerNear` и `PatternInventory`; самый длинный вариант
//! даёт одно вхождение, а не два; `\|` — знак кода; проекция `dacc.rules` с `|` и `\|` читается
//! обратно в тот же шаблон; шаблон с пустым вариантом отказывает с названной причиной.

use dacc_rules::{parse_rules, render_rules, AllowEntry, MeasureBuf, Rule, PROJECTION_HEADER};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

const ACTION: &str = "fix the violation or record known debt";

fn forbidden(id: &str, pattern: &str, production_only: bool) -> Rule {
    Rule::new(
        id,
        MeasureBuf::ForbiddenPattern {
            pattern: pattern.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only,
        },
    )
}

fn marker(id: &str, pattern: &str) -> Rule {
    Rule::new(
        id,
        MeasureBuf::MarkerNear {
            pattern: pattern.to_owned(),
            marker: "SAFETY:".to_owned(),
            window: 1,
            scope: vec!["src/**".to_owned()],
            production_only: true,
        },
    )
}

fn inventory(id: &str, pattern: &str, mode: &str) -> Rule {
    Rule::new(
        id,
        MeasureBuf::PatternInventory {
            pattern: pattern.to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: true,
            mode: mode.to_owned(),
        },
    )
}

fn entry(rule: &str, path: &str, count: usize, discharge: &str) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: discharge.to_owned(),
    }
}

// --- ForbiddenPattern ---

const PANICKING: &str = "pub fn f(v: Option<u8>, r: Result<u8, ()>) -> u8 {\n    let a = v.unwrap();\n    let b = r.expect(\"m\");\n    let c = v.unwrap_or(1);\n    a + b + c\n}\n";

#[test]
fn any_alternative_in_production_code_is_named_once_with_the_canonical_pattern() {
    let f = Fixture::new();
    f.file("src/a.rs", PANICKING);
    let v = f.check(&[forbidden("r-panics", ".unwrap( | .expect(", true)], &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/a.rs: r-panics: pattern `.unwrap( | .expect(` forbidden at lines 2, 3 — {ACTION}"
        )]
    );
}

#[test]
fn the_same_alternatives_outside_code_and_in_test_code_pass() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "//! Calls .unwrap() and .expect(\"m\") only in the tests.\n\
         // v.unwrap()\n\
         pub const NOTE: &str = \"v.unwrap(); r.expect(\\\"m\\\")\";\n\
         #[cfg(test)]\n\
         mod tests {\n    fn t(v: Option<u8>) { v.unwrap(); v.expect(\"m\"); }\n}\n",
    );
    let rules = [forbidden("r-panics", ".unwrap( | .expect(", true)];
    assert!(f.check(&rules, &[]).is_ok());
    // Контроль: без `production_only` тестовый код ловится, оба варианта.
    let strict = [forbidden("r-panics", ".unwrap( | .expect(", false)];
    assert_eq!(
        f.check(&strict, &[]).errors,
        [format!(
            "src/a.rs: r-panics: pattern `.unwrap( | .expect(` forbidden at lines 6, 6 — {ACTION}"
        )]
    );
}

/// Самый длинный вариант в позиции даёт одно вхождение: известный долг — число вхождений.
#[test]
fn known_debt_counts_one_occurrence_for_the_longest_alternative() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "pub fn f() -> Option<String> {\n    std::env::var(\"X\").ok()\n}\n",
    );
    let rules = [forbidden("r-env", "std::env::var | env::var", true)];
    assert!(f
        .check(&rules, &[entry("r-env", "src/a.rs", 1, "w-env")])
        .is_ok());
    // Два вхождения насчитали бы короткий вариант внутри длинного; запись о двух устарела.
    let stale = f.check(&rules, &[entry("r-env", "src/a.rs", 2, "w-env")]);
    assert_eq!(
        stale.errors,
        ["src/a.rs: r-env: measure 1 is below the recorded 2 — lower the allow entry to 1"]
    );
}

/// Знак кода и разделитель вместе: `||` в коде, `unwrap(` как второй вариант.
#[test]
fn a_code_pipe_and_a_separator_in_one_pattern() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "pub fn f(a: bool, b: bool, v: Option<bool>) -> bool {\n    let c = a | b;\n    let d = a || b;\n    d && c && v.unwrap()\n}\n",
    );
    let v = f.check(&[forbidden("r-or", "a \\|\\| b | .unwrap(", true)], &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/a.rs: r-or: pattern `a\\|\\|b | .unwrap(` forbidden at lines 3, 4 — {ACTION}"
        )]
    );
}

#[test]
fn a_rule_built_by_hand_with_an_empty_alternative_is_an_error_not_a_silent_pass() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "pub fn f(a: bool, b: bool) -> bool { a || b }\n",
    );
    let v = f.check(&[forbidden("r-or", "a || b", true)], &[]);
    assert_eq!(v.errors.len(), 1, "{:?}", v.errors);
    assert!(
        v.errors[0].contains("invalid measure")
            && v.errors[0].contains("empty alternative")
            && v.errors[0].contains("\\|"),
        "{:?}",
        v.errors
    );
}

// --- MarkerNear ---

#[test]
fn every_alternative_needs_its_marker_and_the_message_lists_the_unmarked_ones() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "// SAFETY: sound.\nunsafe impl Send for A {}\n\nfn f() {\n    unsafe { g() }\n}\nunsafe impl Sync for B {}\n",
    );
    let v = f.check(&[marker("r-safety", "unsafe { | unsafe impl")], &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/a.rs: r-safety: pattern `unsafe{{ | unsafe impl` without marker `SAFETY:` within 1 line at lines 5, 7 — {ACTION}"
        )]
    );
    // Контроль: с пометкой у каждого вхождения ошибок нет.
    f.file(
        "src/a.rs",
        "// SAFETY: sound.\nunsafe impl Send for A {}\n\nfn f() {\n    // SAFETY: valid.\n    unsafe { g() }\n}\n// SAFETY: sound.\nunsafe impl Sync for B {}\n",
    );
    assert!(f
        .check(&[marker("r-safety", "unsafe { | unsafe impl")], &[])
        .is_ok());
}

/// Добавленный вариант, что содержит прежний, забирает у него вхождение: у `; unsafe {` вхождение
/// начинается строкой выше, и пометка рядом с `;` засчитывается ему, а `unsafe {` на строке ниже
/// остаётся без пометки. Нарушение исчезает; храповик такую смену обязан считать ослаблением.
#[test]
fn an_added_alternative_that_hides_an_unmarked_occurrence_is_a_loosening() {
    let f = Fixture::new();
    f.file(
        "src/a.rs",
        "fn f() {\n    let a = g(); // SAFETY: about g\n    unsafe { h() }\n}\n",
    );
    let at_window_0 = |pattern: &str| {
        let mut rule = marker("r-safety", pattern);
        rule.measure = MeasureBuf::MarkerNear {
            pattern: pattern.to_owned(),
            marker: "SAFETY:".to_owned(),
            window: 0,
            scope: vec!["src/**".to_owned()],
            production_only: true,
        };
        rule
    };
    let (old, new) = (
        at_window_0("unsafe {"),
        at_window_0("unsafe { | ; unsafe {"),
    );
    assert_eq!(
        f.check(std::slice::from_ref(&old), &[]).errors,
        [format!(
            "src/a.rs: r-safety: pattern `unsafe{{` without marker `SAFETY:` within 0 lines at line 3 — {ACTION}"
        )]
    );
    // Новый шаблон нарушения не видит: вхождение `; unsafe {` занимает строки 2 и 3.
    assert!(f.check(std::slice::from_ref(&new), &[]).is_ok());
    let knobs = old.measure.loosened_by(&new.measure);
    assert_eq!(knobs.len(), 1, "{knobs:?}");
    assert_eq!(knobs[0].knob, "pattern changed");
    assert!(
        knobs[0]
            .detail
            .contains("alternative `;unsafe{` can take the position of `unsafe{`"),
        "{}",
        knobs[0].detail
    );
}

/// То же для счёта: `a a` — одно вхождение вместо двух, и храповик долга видит «меньше».
#[test]
fn an_added_alternative_that_takes_occurrences_lowers_the_count_and_costs_a_knob() {
    let f = Fixture::new();
    f.file("src/a.rs", "pub fn f() { a a }\n");
    let (old, new) = (
        forbidden("r-x", "a", true),
        forbidden("r-x", "a | a a", true),
    );
    let count = |rule: &Rule| f.check(std::slice::from_ref(rule), &[]).errors;
    assert_eq!(
        count(&old),
        [format!(
            "src/a.rs: r-x: pattern `a` forbidden at lines 1, 1 — {ACTION}"
        )]
    );
    assert_eq!(
        count(&new),
        [format!(
            "src/a.rs: r-x: pattern `a | a a` forbidden at line 1 — {ACTION}"
        )]
    );
    assert_eq!(old.measure.loosened_by(&new.measure).len(), 1);
}

// --- PatternInventory ---

const SITES: &str =
    "pub unsafe fn a() {}\nfn b() {\n    unsafe { c() }\n}\nunsafe impl Send for A {}\n";

#[test]
fn the_inventory_counts_the_occurrences_of_every_alternative() {
    let f = Fixture::new();
    f.file("src/a.rs", SITES);
    let pin = |count| entry("r-unsafe", "src/a.rs", count, "inventory");
    let rules = [inventory(
        "r-unsafe",
        "unsafe { | unsafe impl | unsafe fn",
        "exact",
    )];
    assert!(f.check(&rules, &[pin(3)]).is_ok());
    let over = f.check(&rules, &[pin(2)]);
    assert_eq!(
        over.errors,
        ["src/a.rs: r-unsafe: pattern `unsafe{ | unsafe impl | unsafe fn`: the inventory expects 2 occurrences, found 3 at lines 1, 3, 5 — remove the new occurrence or record it in the inventory"]
    );
    let under = f.check(&rules, &[pin(4)]);
    assert_eq!(
        under.errors,
        ["src/a.rs: r-unsafe: pattern `unsafe{ | unsafe impl | unsafe fn`: the inventory expects 4 occurrences, found 3 — lower the inventory entry to 3"]
    );
    // Один вариант из трёх — два других не закреплены.
    let one = [inventory("r-unsafe", "unsafe {", "exact")];
    assert!(f.check(&one, &[pin(1)]).is_ok());
}

// --- проекция dacc.rules ---

#[test]
fn the_projection_writes_a_pipe_as_it_is_and_a_backslash_pipe_with_the_backslash_doubled() {
    let rules = vec![
        forbidden("r-panics", ".unwrap( | .expect(", true),
        forbidden("r-or", "a \\|\\| b | \\|x\\|", false),
        marker("r-safety", "unsafe { | unsafe impl"),
        inventory("r-unsafe", "unsafe { | \\|", "ratchet-down"),
    ];
    let text = render_rules(&rules);
    let want = format!(
        "{PROJECTION_HEADER}\n\
         r-panics\tforbidden-pattern\tpattern=.unwrap( | .expect(,scope=src/**,production_only=true\n\
         r-or\tforbidden-pattern\tpattern=a \\\\|\\\\| b | \\\\|x\\\\|,scope=src/**,production_only=false\n\
         r-safety\tmarker-near\tpattern=unsafe {{ | unsafe impl,marker=SAFETY:,window=1,scope=src/**,production_only=true\n\
         r-unsafe\tpattern-inventory\tpattern=unsafe {{ | \\\\|,scope=src/**,production_only=true,mode=ratchet-down\n"
    );
    assert_eq!(text, want);
    assert_eq!(
        parse_rules(&text).expect("the projection reads back"),
        rules
    );
    // Круг до конца: прочитанное пишется теми же байтами.
    assert_eq!(render_rules(&parse_rules(&text).unwrap()), text);
}

#[test]
fn the_registry_form_and_the_parsed_form_of_a_pattern_with_alternatives_agree() {
    use dacc_rules::Measure;
    let measure = Measure::ForbiddenPattern {
        pattern: "a \\|\\| b | .unwrap(",
        scope: &["src/**"],
        production_only: true,
    };
    assert_eq!(
        measure.params(),
        "pattern=a \\\\|\\\\| b | .unwrap(,scope=src/**,production_only=true"
    );
    let buf: MeasureBuf = measure.to_buf().expect("a valid pattern");
    assert_eq!(
        buf,
        MeasureBuf::ForbiddenPattern {
            pattern: "a \\|\\| b | .unwrap(".to_owned(),
            scope: vec!["src/**".to_owned()],
            production_only: true,
        }
    );
}

/// Одиночная `\` в значении проекции — неизвестное экранирование: `\|` в `dacc.rules` пишется
/// `\\|`, а порождает его `emit`.
#[test]
fn a_single_backslash_before_a_pipe_in_the_projection_text_is_an_unknown_escape() {
    let err = parse_rules(&format!(
        "{PROJECTION_HEADER}\nr-or\tforbidden-pattern\tpattern=a \\|\\| b,scope=src/**,production_only=true\n"
    ))
    .expect_err("an unknown escape");
    assert!(
        err.contains("line 2") && err.contains("unknown escape"),
        "{err}"
    );
}

/// Шаблон с пустым вариантом в проекции — отказ: он называет строку проекции, параметр и причину.
#[test]
fn a_projection_pattern_with_an_empty_alternative_is_refused_with_the_line_and_the_parameter() {
    for pattern in ["a || b", "|x|", "a |"] {
        let err = parse_rules(&format!(
            "{PROJECTION_HEADER}\nr-or\tforbidden-pattern\tpattern={pattern},scope=src/**,production_only=true\n"
        ))
        .expect_err(pattern);
        assert!(
            err.contains("line 2")
                && err.contains("parameter `pattern`")
                && err.contains("empty alternative")
                && err.contains("\\|"),
            "{pattern}: {err}"
        );
    }
    // Тот же шаблон, записанный с `\|`, читается.
    let ok = parse_rules(&format!(
        "{PROJECTION_HEADER}\nr-or\tforbidden-pattern\tpattern=a \\\\|\\\\| b,scope=src/**,production_only=true\n"
    ));
    assert!(ok.is_ok(), "{ok:?}");
}

#[test]
fn a_duplicate_alternative_and_an_attribute_with_a_pipe_are_refused_when_the_projection_is_read() {
    let dup = parse_rules(&format!(
        "{PROJECTION_HEADER}\nr-x\tforbidden-pattern\tpattern=a b | a  b,scope=src/**,production_only=true\n"
    ))
    .expect_err("a duplicate alternative");
    assert!(
        dup.contains("parameter `pattern`") && dup.contains("twice"),
        "{dup}"
    );
    let attr = parse_rules(&format!(
        "{PROJECTION_HEADER}\nr-x\trequired-attr\tattr=#![deny(a)] | #![deny(b)]\n"
    ))
    .expect_err("an attribute with a pipe");
    assert!(
        attr.contains("parameter `attr`") && attr.contains("alternative"),
        "{attr}"
    );
}
