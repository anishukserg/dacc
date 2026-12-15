//! Пробельные символы Unicode — не содержание: строка из одних только них
//! отвергается так же, как строка из ASCII-пробелов.
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::assertions_on_result_states,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(unused_qualifications, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_core::NonEmptyStr;
use std::panic::catch_unwind;

#[test]
fn unicode_whitespace_only_is_rejected_at_runtime() {
    assert!(catch_unwind(|| NonEmptyStr::new("\u{3000}\u{00A0}")).is_err());
}

#[test]
fn every_white_space_code_point_alone_is_rejected() {
    // Все кодовые точки со свойством White_Space (Unicode PropList).
    let all: &[&'static str] = &[
        "\u{0009}", "\u{000A}", "\u{000B}", "\u{000C}", "\u{000D}", "\u{0020}", "\u{0085}",
        "\u{00A0}", "\u{1680}", "\u{2000}", "\u{2001}", "\u{2002}", "\u{2003}", "\u{2004}",
        "\u{2005}", "\u{2006}", "\u{2007}", "\u{2008}", "\u{2009}", "\u{200A}", "\u{2028}",
        "\u{2029}", "\u{202F}", "\u{205F}", "\u{3000}",
    ];
    for text in all {
        assert!(
            catch_unwind(|| NonEmptyStr::new(text)).is_err(),
            "{text:?} принят как содержание"
        );
    }
}

#[test]
fn rejection_matches_std_white_space_for_every_char() {
    // `char::is_whitespace` — это и есть White_Space; ручной список байтов
    // обязан совпасть с ним на каждой кодовой точке.
    for c in char::MIN..=char::MAX {
        let text: &'static str = Box::leak(c.to_string().into_boxed_str());
        let rejected = std::panic::catch_unwind(|| NonEmptyStr::new(text)).is_err();
        assert_eq!(rejected, c.is_whitespace(), "U+{:04X}", c as u32);
    }
}

#[test]
fn content_next_to_unicode_whitespace_is_accepted() {
    assert_eq!(
        NonEmptyStr::new("\u{3000}x\u{00A0}").as_str(),
        "\u{3000}x\u{00A0}"
    );
    assert_eq!(NonEmptyStr::new("Анищук").as_str(), "Анищук");
}
