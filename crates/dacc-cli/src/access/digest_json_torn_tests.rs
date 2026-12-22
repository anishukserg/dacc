//! Строка cargo, разорванная stderr в журнале шага nextest: сообщение читается, хвост судится
//! отдельной строкой (работа w-digest-torn-line).

use super::*;
use crate::access::digest_parse::parse;

/// Журнал шага nextest из упавшей калитки: nextest пишет строку JSON cargo и её перевод
/// строки двумя записями, «error» из stderr cargo легло между ними (не воспроизводится
/// без гонки, поэтому журнал собран по снятой форме). `torn == false` — тот же журнал без
/// разрыва: «error» и «: could not compile…» одной строкой, как печатает cargo.
fn linker_log(torn: bool) -> String {
    let (before, after) = if torn {
        ("error\n", ": could not")
    } else {
        ("\n", "error: could not")
    };
    let message = r#"{"reason": "compiler-message", "package_id": "path+file:///x/probe#0.1.0", "message": {"level": "error", "rendered": "error: linking with `cc` failed: exit status: 1\n  |\n  = note: rust-lld: error: unable to find library -lx\n", "spans": [], "code": null, "children": [], "message": "linking with `cc` failed: exit status: 1"}}"#;
    format!(
        "   Compiling probe v0.1.0 (/x/probe)\n{message}{before}\
         {after} compile `probe` (lib test) due to 1 previous error\n\
         {{\"reason\":\"build-finished\",\"success\":false}}\n\
         error: command `cargo test --no-run` exited with code 101\n"
    )
}

#[test]
fn a_message_torn_by_stderr_keeps_its_head_and_its_rendered_cause() {
    let log = linker_log(true);
    let digest = parse(&log);
    assert_eq!(digest.errors.len(), 1, "{:?}", digest.errors);
    let head = &digest.errors[0].head;
    assert!(head.starts_with("linking with `cc` failed"), "{head}");
    // Хвост — часть той же строки: «suppressed» тот же, что у журнала без разрыва.
    let healthy = crate::access::digest::read(&linker_log(false));
    assert_eq!(
        crate::access::digest::read(&log).suppressed,
        healthy.suppressed
    );
    let rendered = spanless_rendered(&log);
    assert_eq!(rendered.len(), 1);
    assert!(
        rendered[0].contains("unable to find library -lx"),
        "{rendered:?}"
    );
    // Раздел «errors without a span» digest печатает, как на целой строке.
    let extras = crate::access::digest::extras(&digest, &log);
    assert!(
        extras.contains("errors without a span, as the compiler rendered them:")
            && extras.contains("unable to find library -lx"),
        "{extras}"
    );
}

#[test]
fn a_tail_that_starts_a_cargo_line_is_read_as_a_message_of_its_own() {
    let one =
        r#"{"reason":"compiler-message","message":{"level":"error","message":"one","spans":[]}}"#;
    let two = r#"{"reason": "compiler-message", "message": {"level": "error", "message": "two", "spans": []}}"#;
    let torn = format!("{one}{two}text after\n");
    let split = split_line(&torn);
    assert_eq!(split.messages.len(), 2);
    assert_eq!((split.rest, split.refusal), ("text after\n", None));
    let digest = parse(&format!("{one}{two}error\n"));
    let heads: Vec<_> = digest.errors.iter().map(|msg| msg.head.as_str()).collect();
    assert_eq!(heads, ["one", "two"]);
    // Хвост-текст судится теми же проверками, что строка: заголовок ошибки в нём — ошибка.
    let digest = parse(&format!("{one}error: boom\n"));
    let heads: Vec<_> = digest.errors.iter().map(|msg| msg.head.as_str()).collect();
    assert_eq!(heads, ["one", "boom"]);
    // Хвост, который читатель отверг, — отдельная строка в форме cargo: отказ с классом.
    let digest = parse(&format!("{one}{{\"reason\":\"cut\n"));
    assert_eq!(digest.errors.len(), 2);
    assert!(
        digest.errors[1].head.contains("cut inside a value"),
        "{:?}",
        digest.errors
    );
}

/// Сообщение об ошибке без спана, как его печатает cargo.
const BOOM: &str =
    r#"{"reason":"compiler-message","message":{"level":"error","message":"boom","spans":[]}}"#;

#[test]
fn a_torn_message_after_a_heading_without_a_span_is_counted_once() {
    // Заголовок без спана перед строкой просит судить следующую заново: просьба хвоста не должна
    // вернуть общему циклу всю строку, иначе сообщение учтётся дважды.
    let heading = "warning: build failed, waiting for other jobs to finish...\n";
    let healthy =
        crate::access::digest::read(&format!("{heading}{BOOM}\nerror: could not compile `b`\n"));
    // Хвост «error» и строка «: could not compile…» — те же три строки, что у целого журнала.
    let torn =
        crate::access::digest::read(&format!("{heading}{BOOM}error\n: could not compile `b`\n"));
    // Хвост — вся строка «error: could not compile…»: строк две, и вторая показана сообщением,
    // так что пропущена только строка предупреждения (правило: строка показана, если показана
    // любая её часть).
    let merged =
        crate::access::digest::read(&format!("{heading}{BOOM}error: could not compile `b`\n"));
    for (digest, suppressed) in [(&torn, healthy.suppressed), (&merged, 1)] {
        assert_eq!(digest.errors.len(), 1, "{:?}", digest.errors);
        assert_eq!(
            (digest.errors[0].head.as_str(), digest.errors[0].count),
            ("boom", 1)
        );
        assert_eq!(digest.suppressed, suppressed);
    }
}

#[test]
fn a_broken_tail_that_is_not_cargo_shaped_after_a_message_is_text() {
    // `{broken` не начинается с `{"reason":`: это текст, а не потерянное сообщение cargo.
    let digest = parse(&format!("{BOOM}{{broken\n"));
    let heads: Vec<_> = digest.errors.iter().map(|msg| msg.head.as_str()).collect();
    assert_eq!(heads, ["boom"]);
}

/// Разобранный журнал: число ошибок с головами, «suppressed» и число строк.
fn counted(log: &str) -> (Vec<String>, usize, usize) {
    let digest = crate::access::digest::read(log);
    let heads = digest.errors.iter().map(|msg| msg.head.clone()).collect();
    (heads, digest.suppressed, digest.lines)
}

#[test]
fn a_line_shown_by_its_message_is_not_counted_as_suppressed() {
    let heads = |names: &[&str]| {
        names
            .iter()
            .map(|&name| name.to_owned())
            .collect::<Vec<_>>()
    };
    // (а) Вся строка — сообщение с хвостом, производным от него: показана, ни одной пропущенной.
    let one = format!("{BOOM}error: could not compile `b`\n");
    assert_eq!(counted(&one), (heads(&["boom"]), 0, 1));
    // (б) Предупреждение, сообщение с хвостом-заголовком и строка спана: пропущено предупреждение.
    // Целый журнал, где заголовок стоит строкой отдельно, — на одну строку длиннее.
    let spanned = format!(
        "warning: build failed, waiting for other jobs to finish...\n{BOOM}error[E0425]: cannot find value `x`\n --> src/lib.rs:1:1\n"
    );
    let whole = format!(
        "warning: build failed, waiting for other jobs to finish...\n{BOOM}\nerror[E0425]: cannot find value `x`\n --> src/lib.rs:1:1\n"
    );
    let (torn, whole) = (counted(&spanned), counted(&whole));
    assert_eq!(torn.0, whole.0);
    assert_eq!((torn.1, torn.2, whole.1, whole.2), (1, 3, 1, 4));
    // (в) Ошибка без спана, затем сообщение с хвостом-итогом: обе строки показаны.
    let linking = format!(
        "error: linking with `cc` failed: exit status: 1\n{BOOM}error: could not compile `b`\n"
    );
    assert_eq!(
        counted(&linking),
        (
            heads(&["boom", "linking with `cc` failed: exit status: 1"]),
            0,
            2
        )
    );
    // Итог без корня остаётся свидетельством провала: из хвоста он не пропадает.
    let warning =
        r#"{"reason":"compiler-message","message":{"level":"warning","message":"w","spans":[]}}"#;
    let no_root = counted(&format!("{warning}error: could not compile `b`\n"));
    assert_eq!(no_root.0, heads(&["could not compile `b`"]));
}

#[test]
fn a_short_unicode_escape_names_its_cause_by_what_follows_it() {
    let text = |input: &str| json_read::parse(input).expect_err("отказ");
    // Вход кончился на цифрах — обрыв; иначе чужой знак там, где нужны цифры.
    assert!(text(r#""\u0"#).contains("cut short"), "{}", text(r#""\u0"#));
    assert!(
        text(r#""\u0""#).contains("needs four hex digits"),
        "{}",
        text(r#""\u0""#)
    );
}
