use super::*;

fn spec(origin: Origin) -> WorkSpec {
    WorkSpec {
        id: "w-fix-gitignore".to_owned(),
        slice: "s-minimal-work-layer".to_owned(),
        title: "Поправить gitignore".to_owned(),
        outcome: "Файл записан".to_owned(),
        taxon: "Cli".to_owned(),
        radius: "Local".to_owned(),
        origin,
        cycles: 1,
    }
}

#[test]
fn renders_a_decision_work_file() {
    let text = spec(Origin::Decision("adr-2026-005".to_owned())).render(Form::Direct);
    assert!(
        text.contains("dacc_work::work!(\"w-fix-gitignore\","),
        "{text}"
    );
    assert!(
        text.contains("slice: crate::slice::s_minimal_work_layer,"),
        "{text}"
    );
    assert!(
        text.contains("origin: WorkOrigin::Decision(crate::adr::adr_2026_005),"),
        "{text}"
    );
    assert!(text.contains("taxon: taxon!(Subsystem, Cli),"), "{text}");
    assert!(text.contains("radius: BlastRadius::Local,"), "{text}");
    assert!(!text.contains("InquiryOutcome"), "{text}");
}

#[test]
fn renders_an_inquiry_work_file() {
    let text = spec(Origin::Inquiry {
        question: "Что?".to_owned(),
        produces: "Adr".to_owned(),
        timebox: 5,
    })
    .render(Form::Direct);
    assert!(
        text.contains("use dacc_work::{InquiryOutcome, WorkOrigin};"),
        "{text}"
    );
    assert!(text.contains("use std::num::NonZeroU16;"), "{text}");
    assert!(text.contains("produces: InquiryOutcome::Adr,"), "{text}");
    assert!(
        text.contains("timebox_days: NonZeroU16::new(5).unwrap()"),
        "{text}"
    );
}

#[test]
fn renders_an_obligation_work_file() {
    let text = spec(Origin::Obligation("o-fix-x".to_owned())).render(Form::Direct);
    assert!(
        text.contains("origin: WorkOrigin::Obligation(crate::obligation::o_fix_x),"),
        "{text}"
    );
}

#[test]
fn renders_a_request_work_file() {
    let text = spec(Origin::Request("i-ask".to_owned())).render(Form::Direct);
    assert!(
        text.contains("origin: WorkOrigin::Request(crate::intake::i_ask),"),
        "{text}"
    );
}

#[test]
fn renders_a_defect_work_file() {
    let text = spec(Origin::Defect {
        rfc: "rfc-2026-002".to_owned(),
        violated: "обещание \"нарушено\"".to_owned(),
    })
    .render(Form::Direct);
    assert!(
        text.contains("origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new(\"обещание \\\"нарушено\\\"\") },"),
        "{text}"
    );
    assert!(!text.contains("limitation"), "{text}");
}

#[test]
fn escapes_quotes_backslashes_and_newlines() {
    assert_eq!(rust_string("a\"b"), "\"a\\\"b\"");
    assert_eq!(rust_string("a\\b"), "\"a\\\\b\"");
    assert_eq!(rust_string("a\nb"), "\"a\\nb\"");
}

#[test]
fn parses_a_decision_invocation() {
    let words = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let parsed = WorkSpec::parse(&words(&[
        "w-fix",
        "--slice",
        "s-minimal-work-layer",
        "--title",
        "Заголовок",
        "--outcome",
        "Исход",
        "--taxon",
        "cli",
        "--radius",
        "local",
        "--origin",
        "decision",
        "--adr",
        "adr-2026-005",
    ]))
    .unwrap();
    // Имя таксона сверяется с таксономией проекта позже, при открытии репозитория.
    assert_eq!(parsed.taxon, "cli");
    assert_eq!(parsed.radius, "Local");
    assert!(matches!(parsed.origin, Origin::Decision(_)));
}

#[test]
fn parses_an_obligation_invocation() {
    let words = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let parsed = WorkSpec::parse(&words(&[
        "w-fix",
        "--slice",
        "s-minimal-work-layer",
        "--title",
        "Заголовок",
        "--outcome",
        "Исход",
        "--taxon",
        "cli",
        "--radius",
        "local",
        "--origin",
        "obligation",
        "--obligation",
        "o-fix-x",
    ]))
    .unwrap();
    assert!(matches!(parsed.origin, Origin::Obligation(_)));
}

#[test]
fn obligation_origin_requires_the_obligation() {
    let words = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let err = match WorkSpec::parse(&words(&[
        "w-fix",
        "--slice",
        "s-minimal-work-layer",
        "--title",
        "Заголовок",
        "--outcome",
        "Исход",
        "--taxon",
        "cli",
        "--radius",
        "local",
        "--origin",
        "obligation",
    ])) {
        Err(err) => err,
        Ok(_) => panic!("obligation origin without --obligation was accepted"),
    };
    assert!(err.reason().contains("--obligation"), "{}", err.reason());
}
