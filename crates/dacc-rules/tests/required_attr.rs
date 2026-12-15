//! Мера `RequiredAttr` на крейтах-фикстурах (работа w-rule-required-attr, решение 68): корневой
//! файл крейта несёт внутренний атрибут, равный `attr` токен в токен. Где у компилятора или
//! clippy есть lint, правило не повторяет его проверку, а требует, чтобы lint был включён.
//!
//! Это пары «атака — контроль»: корень без атрибута роняет проверку, корень с ним (в любой
//! раскладке пробелов) — нет; другой атрибут, атрибут не в корне, не внутренний, не на верхнем
//! уровне и не токены (комментарий, строка) не засчитываются. Известный долг корня — 0 или 1.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 6 мест на 2026-12-15")]

#[path = "support/fixture.rs"]
mod fixture;
use dacc_rules::{AllowEntry, MeasureBuf, Rule};
use fixture::Fixture;

/// Атрибут пилота A: 23 корня крейтов несут его, два — нет, и этого никто не проверял.
const UNWRAP: &str = "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]";
/// Тот же атрибут в каноническом виде сообщения: токены без пробелов между ними.
const UNWRAP_SHOWN: &str = "#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]";
const ACTION: &str = "fix the violation or record known debt";

fn attr_rule(id: &str, attr: &str) -> Rule {
    Rule::new(
        id,
        MeasureBuf::RequiredAttr {
            attr: attr.to_owned(),
        },
    )
}

fn unwrap_rule() -> Vec<Rule> {
    vec![attr_rule("r-unwrap", UNWRAP)]
}

fn allow(rule: &str, path: &str, count: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: "w-unwrap".to_owned(),
    }
}

/// Сообщение о корне без атрибута.
fn missing(path: &str, shown: &str) -> String {
    format!(
        "{path}: r-unwrap: required inner attribute `{shown}` is missing from the crate root — {ACTION}"
    )
}

/// Ошибки правила `r-unwrap` для крейта с корнем `src/lib.rs` из `lib`.
fn errors_of(lib: &str) -> Vec<String> {
    let f = Fixture::new();
    f.file("src/lib.rs", lib);
    f.check(&unwrap_rule(), &[]).errors
}

// --- атака: корень без атрибута ---

#[test]
fn a_root_without_the_attribute_fails_naming_the_rule_and_the_attribute() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Lib.\npub fn a() {}\n");
    let v = f.check(&unwrap_rule(), &[]);
    assert_eq!(v.errors, [missing("src/lib.rs", UNWRAP_SHOWN)]);
    assert!(!v.is_ok());
}

#[test]
fn a_root_with_the_attribute_passes() {
    let f = Fixture::new();
    f.file(
        "src/lib.rs",
        &format!("//! Lib.\n{UNWRAP}\npub fn a() {{}}\n"),
    );
    let v = f.check(&unwrap_rule(), &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
}

/// Атрибут находят среди других внутренних атрибутов, после документирующего комментария и в
/// любом числе экземпляров.
#[test]
fn the_attribute_is_found_among_other_inner_attributes() {
    let lib = format!(
        "//! Lib.\n#![forbid(unsafe_code)]\n{UNWRAP}\n#![warn(missing_docs)]\n{UNWRAP}\npub fn a() {{}}\n"
    );
    assert!(errors_of(&lib).is_empty());
}

// --- контроль: пробелы, переводы строк и комментарии внутри атрибута не значат ничего ---

#[test]
fn whitespace_line_breaks_and_comments_inside_the_attribute_do_not_matter() {
    for (name, attr) in [
        (
            "no spaces",
            "#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]",
        ),
        (
            "line breaks and indentation",
            "#![cfg_attr(\n    not(test),\n    deny(\n        clippy::unwrap_used,\n        clippy::expect_used\n    )\n)]",
        ),
        (
            "spaces around every sign",
            "# ! [ cfg_attr ( not ( test ) , deny ( clippy :: unwrap_used , clippy :: expect_used ) ) ]",
        ),
        (
            "comments inside",
            "#![cfg_attr(not(test), /* both */ deny(clippy::unwrap_used, // one\n clippy::expect_used))]",
        ),
        (
            "tabs and carriage returns",
            "#![cfg_attr(\r\n\tnot(test),\r\n\tdeny(clippy::unwrap_used, clippy::expect_used)\r\n)]",
        ),
    ] {
        let errors = errors_of(&format!("{attr}\npub fn a() {{}}\n"));
        assert!(errors.is_empty(), "{name}: {errors:?}");
    }
}

/// То же правило, записанное с другой раскладкой пробелов, — то же правило.
#[test]
fn the_required_attribute_may_be_written_with_any_whitespace_too() {
    let f = Fixture::new();
    f.file("src/lib.rs", &format!("{UNWRAP}\npub fn a() {{}}\n"));
    for attr in [
        "#![cfg_attr(not(test),deny(clippy::unwrap_used,clippy::expect_used))]",
        "#![cfg_attr(\n  not(test),\n  deny(clippy::unwrap_used, clippy::expect_used)\n)]",
    ] {
        let v = f.check(&[attr_rule("r-unwrap", attr)], &[]);
        assert!(v.is_ok(), "{attr}: {:?}", v.errors);
    }
}

// --- атака: другой атрибут не засчитывается; подчинения нет ни в одну сторону ---

#[test]
fn a_different_attribute_does_not_satisfy_the_rule() {
    for (name, attr) in [
        (
            "without cfg_attr (stricter in tests, still not equal)",
            "#![deny(clippy::unwrap_used, clippy::expect_used)]",
        ),
        (
            "forbid instead of deny",
            "#![cfg_attr(not(test), forbid(clippy::unwrap_used, clippy::expect_used))]",
        ),
        (
            "fewer lints",
            "#![cfg_attr(not(test), deny(clippy::unwrap_used))]",
        ),
        (
            "more lints",
            "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]",
        ),
        (
            "lints in another order",
            "#![cfg_attr(not(test), deny(clippy::expect_used, clippy::unwrap_used))]",
        ),
        (
            "a trailing comma",
            "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used,))]",
        ),
        (
            "warn instead of deny",
            "#![cfg_attr(not(test), warn(clippy::unwrap_used, clippy::expect_used))]",
        ),
        (
            "another condition",
            "#![cfg_attr(not(debug_assertions), deny(clippy::unwrap_used, clippy::expect_used))]",
        ),
    ] {
        let errors = errors_of(&format!("{attr}\npub fn a() {{}}\n"));
        assert_eq!(errors, [missing("src/lib.rs", UNWRAP_SHOWN)], "{name}");
    }
}

/// Подчинения нет и в обратную сторону: обязательный `deny(..)` не удовлетворяется формой с
/// `cfg_attr`, хотя она действует и вне тестов.
#[test]
fn the_cfg_attr_form_does_not_satisfy_the_plain_form_either() {
    let f = Fixture::new();
    f.file("src/lib.rs", &format!("{UNWRAP}\npub fn a() {{}}\n"));
    let plain = "#![deny(clippy::unwrap_used, clippy::expect_used)]";
    let v = f.check(&[attr_rule("r-unwrap", plain)], &[]);
    assert_eq!(
        v.errors,
        [format!(
            "src/lib.rs: r-unwrap: required inner attribute `#![deny(clippy::unwrap_used,clippy::expect_used)]` is missing from the crate root — {ACTION}"
        )]
    );
}

// --- атака: то, что не внутренний атрибут корня на верхнем уровне, не засчитывается ---

#[test]
fn what_is_not_an_inner_attribute_of_the_root_does_not_count() {
    let outer = UNWRAP.replacen("#!", "#", 1);
    let cases: [(&str, String); 10] = [
        ("line comment", format!("// {UNWRAP}\npub fn a() {{}}\n")),
        (
            "block comment",
            format!("/* {UNWRAP} */\npub fn a() {{}}\n"),
        ),
        ("doc comment", format!("//! {UNWRAP}\npub fn a() {{}}\n")),
        ("string", format!("pub const S: &str = {UNWRAP:?};\n")),
        (
            "raw string",
            format!("pub const S: &str = r#\"{UNWRAP}\"#;\n"),
        ),
        (
            "outer attribute on an item",
            format!("{outer}\npub fn a() {{}}\n"),
        ),
        (
            "inner attribute of a nested module",
            format!("pub mod inner {{\n    {UNWRAP}\n}}\n"),
        ),
        (
            "inner attribute of a function",
            format!("pub fn a() {{\n    {UNWRAP}\n}}\n"),
        ),
        (
            "body of a macro",
            format!("macro_rules! m {{ () => {{ {UNWRAP} }}; }}\n"),
        ),
        ("inside a macro call", format!("m! {{ {UNWRAP} }}\n")),
    ];
    for (name, lib) in cases {
        let errors = errors_of(&lib);
        assert_eq!(errors, [missing("src/lib.rs", UNWRAP_SHOWN)], "{name}");
    }
}

/// Корень один: атрибут в другом файле крейта, в тесте и в каталоге `tests/` корень не заменяет.
#[test]
fn only_the_root_file_is_judged() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod other;\n")
        .file("src/other.rs", &format!("{UNWRAP}\npub fn a() {{}}\n"))
        .file("tests/it.rs", &format!("{UNWRAP}\nfn it() {{}}\n"));
    let v = f.check(&unwrap_rule(), &[]);
    assert_eq!(v.errors, [missing("src/lib.rs", UNWRAP_SHOWN)]);
    // Контроль: атрибут в корне — и больше ничего не нужно, другие файлы без него не мешают.
    f.file("src/lib.rs", &format!("{UNWRAP}\npub mod other;\n"))
        .file("src/other.rs", "pub fn a() {}\n")
        .file("tests/it.rs", "fn it() {}\n");
    let v = f.check(&unwrap_rule(), &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
}

// --- корневой файл — тот, что назван при проверке ---

#[test]
fn the_root_is_the_file_named_to_the_check_not_src_lib_rs() {
    let f = Fixture::new();
    f.file("src/lib.rs", &format!("{UNWRAP}\n"))
        .file("src/main.rs", "fn main() {}\n")
        .file("lib.rs", "pub fn a() {}\n");
    let rules = unwrap_rule();
    let v = f.check_root("src/main.rs", &rules, &[]);
    assert_eq!(v.errors, [missing("src/main.rs", UNWRAP_SHOWN)]);
    let v = f.check_root("src/lib.rs", &rules, &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    // Корень в каталоге крейта: путь без `src/`, как у `dacc-doc`.
    let v = f.check_root("lib.rs", &rules, &[]);
    assert_eq!(v.errors, [missing("lib.rs", UNWRAP_SHOWN)]);
    f.file("lib.rs", &format!("{UNWRAP}\npub fn a() {{}}\n"));
    let v = f.check_root("lib.rs", &rules, &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
}

/// Корня нет среди просканированных файлов: проверять атрибут не на чем, и это ошибка, а не
/// молчаливый проход.
#[test]
fn a_root_that_is_not_among_the_scanned_files_is_an_error() {
    let f = Fixture::new();
    f.file("src/other.rs", &format!("{UNWRAP}\n"));
    let v = f.check(&unwrap_rule(), &[]);
    assert_eq!(
        v.errors,
        ["src/lib.rs: r-unwrap: the crate root file is not among the scanned sources — pass the root file of the crate"]
    );
}

// --- известный долг: 0 или 1 на корень, храповик двусторонний ---

#[test]
fn known_debt_allows_the_missing_attribute_exactly_once() {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Lib.\npub fn a() {}\n");
    let rules = unwrap_rule();
    // Запись 1 при отсутствующем атрибуте — известный долг.
    let v = f.check(&rules, &[allow("r-unwrap", "src/lib.rs", 1)]);
    assert!(v.is_ok(), "{:?}", v.errors);
    // Без записи — нарушение.
    let v = f.check(&rules, &[]);
    assert_eq!(v.errors, [missing("src/lib.rs", UNWRAP_SHOWN)]);
    // Запись больше нарушений — устаревшая: храповик снизу.
    let v = f.check(&rules, &[allow("r-unwrap", "src/lib.rs", 2)]);
    assert_eq!(
        v.errors,
        ["src/lib.rs: r-unwrap: measure 1 is below the recorded 2 — lower the allow entry to 1"]
    );
}

#[test]
fn an_allow_entry_remains_stale_once_the_attribute_is_added() {
    let f = Fixture::new();
    f.file("src/lib.rs", &format!("{UNWRAP}\npub fn a() {{}}\n"));
    let v = f.check(&unwrap_rule(), &[allow("r-unwrap", "src/lib.rs", 1)]);
    assert_eq!(
        v.errors,
        ["src/lib.rs: r-unwrap: file is within the rule but the allow entry (1) remains — remove the entry"]
    );
}

/// Правило судит один файл, поэтому запись на любой другой — запись на файл, которого оно не
/// сканирует.
#[test]
fn an_allow_entry_for_a_file_other_than_the_root_is_refused() {
    let f = Fixture::new();
    f.file("src/lib.rs", &format!("{UNWRAP}\npub mod other;\n"))
        .file("src/other.rs", "pub fn a() {}\n");
    let v = f.check(&unwrap_rule(), &[allow("r-unwrap", "src/other.rs", 1)]);
    assert_eq!(
        v.errors,
        ["src/other.rs: r-unwrap: allow entry names a file that is not among the scanned sources — remove the entry"]
    );
}

// --- у меры нет области ---

#[test]
fn the_measure_has_no_scope_and_counts_no_scope_files() {
    let f = Fixture::new();
    f.file("src/lib.rs", &format!("{UNWRAP}\n"));
    let rules = unwrap_rule();
    assert_eq!(rules[0].measure.scope(), None);
    let v = f.check(&rules, &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    assert!(v.scope_files.is_empty(), "{:?}", v.scope_files);
}

// --- несколько правил и негодный атрибут ---

#[test]
fn each_required_attribute_is_its_own_rule_with_its_own_debt() {
    let f = Fixture::new();
    f.file("src/lib.rs", "#![forbid(unsafe_code)]\npub fn a() {}\n");
    let rules = [
        attr_rule("r-unsafe", "#![forbid(unsafe_code)]"),
        attr_rule("r-docs", "#![deny(missing_docs)]"),
        attr_rule("r-unwrap", UNWRAP),
    ];
    let v = f.check(&rules, &[allow("r-docs", "src/lib.rs", 1)]);
    assert_eq!(v.errors, [missing("src/lib.rs", UNWRAP_SHOWN)]);
}

#[test]
fn a_hand_built_rule_with_a_bad_attribute_is_an_error_not_a_skipped_check() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub fn a() {}\n");
    for attr in [
        "deny(clippy::unwrap_used)",
        "#[deny(clippy::unwrap_used)]",
        "",
    ] {
        let v = f.check(&[attr_rule("r-unwrap", attr)], &[]);
        assert_eq!(v.errors.len(), 1, "{attr}: {:?}", v.errors);
        assert!(
            v.errors[0].starts_with(".: r-unwrap: invalid measure (parameter `attr`: "),
            "{attr}: {:?}",
            v.errors
        );
    }
}
