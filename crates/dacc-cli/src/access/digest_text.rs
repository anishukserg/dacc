//! Строковые формы журналов диагностики (решение 71): срез префикса времени
//! CI, заголовки error[…]/warning:, спаны, места паники, строки libtest и
//! производные заголовки каскада. Один экземпляр на все формы — текстовый
//! журнал калитки, CI-лог и строки внутри блоков упавших тестов.

/// Префикс времени CI — форма GitHub Actions `2026-10-31T12:34:56.1234567Z` —
/// срезается до разбора: выгруженный журнал несёт его на каждой строке, и без
/// среза ни JSON-строка, ни заголовок error[…] не опознаются.
pub(super) fn strip_time(line: &str) -> &str {
    let bytes = line.as_bytes();
    let digits = |range: std::ops::Range<usize>| {
        bytes
            .get(range)
            .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
    };
    let at = |i: usize, byte: u8| bytes.get(i) == Some(&byte);
    if bytes.len() >= 19
        && digits(0..4)
        && at(4, b'-')
        && digits(5..7)
        && at(7, b'-')
        && digits(8..10)
        && (at(10, b'T') || at(10, b' '))
        && digits(11..13)
        && at(13, b':')
        && digits(14..16)
        && at(16, b':')
        && digits(17..19)
    {
        let mut end = 19;
        if at(end, b'.') {
            end += 1;
            while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
        }
        if at(end, b'Z') || at(end, b'z') {
            end += 1;
        }
        return line[end..].trim_start();
    }
    line
}

/// Заголовок `error[…]`/`error:`/`warning:` — род, код и текст заголовка.
pub(super) fn head_of(trimmed: &str) -> Option<(bool, Option<String>, String)> {
    let (is_error, rest) = if let Some(rest) = trimmed.strip_prefix("error") {
        (true, rest)
    } else {
        (false, trimmed.strip_prefix("warning")?)
    };
    if !rest.starts_with(['[', ':']) {
        return None;
    }
    let (code, rest) = if let Some(bracket) = rest.strip_prefix('[') {
        let (code, rest) = bracket.split_once(']')?;
        (Some(code.to_owned()), rest)
    } else {
        (None, rest)
    };
    let head = rest.strip_prefix(':').unwrap_or(rest).trim().to_owned();
    Some((is_error, code, head))
}

/// Заголовок rendered без префикса «error[…]»/«warning:»: он свёрнут в поля.
pub(super) fn strip_head(head: &str) -> String {
    match head_of(head.trim()) {
        Some((_, _, head)) => head,
        None => head.trim().to_owned(),
    }
}

/// ` --> файл:строка:столбец` — спан заголовка перед ним.
pub(super) fn span_of(trimmed: &str) -> Option<(String, usize, usize)> {
    let rest = trimmed.strip_prefix("--> ")?.trim();
    let mut parts = rest.rsplitn(3, ':');
    let column = parts.next()?.parse().ok()?;
    let line = parts.next()?.parse().ok()?;
    let file = parts.next()?.to_owned();
    Some((file, line, column))
}

/// `thread 'имя' (pid) panicked at файл:строка:столбец:` — место паники.
pub(super) fn panic_place(trimmed: &str) -> Option<String> {
    let rest = trimmed.strip_prefix("thread '")?;
    let panicked = rest.find("panicked at ")?;
    let place = &rest[panicked + "panicked at ".len()..];
    Some(place.trim_end_matches(':').to_owned())
}

/// `test имя … ok|FAILED|ignored` — имя и исход.
pub(super) fn test_line(trimmed: &str) -> Option<(String, &'_ str)> {
    let rest = trimmed.strip_prefix("test ")?.trim_end();
    let (name, state) = rest.rsplit_once(" ... ")?;
    if name.is_empty() || !matches!(state, "ok" | "FAILED" | "ignored") {
        return None;
    }
    Some((name.to_owned(), state))
}

/// Число перед хвостом сводной строки: «N passed;».
pub(super) fn count_after(line: &str, tail: &str) -> usize {
    line.split(tail)
        .next()
        .and_then(|before| before.rsplit(char::is_whitespace).next())
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

/// Длинную строку сообщения ужимает до разумного поля digest.
pub(super) fn squeeze(text: &str) -> String {
    if text.chars().count() > 160 {
        text.chars().take(157).collect::<String>() + "…"
    } else {
        text.to_owned()
    }
}

/// Производный заголовок без кода и спана: каскад компилятора и итоги cargo.
/// Решение 71: производные сворачиваются счётчиком, счёт ошибок — корневые
/// причины; заголовок с кодом или спаном всегда корневой.
pub(super) fn derivative(is_error: bool, code: &Option<String>, file: &str, head: &str) -> bool {
    if code.is_some() || !file.is_empty() {
        return false;
    }
    let head = head.trim();
    if is_error {
        [
            "could not compile",
            "aborting due to",
            "test failed, to rerun",
            "doctest failed",
        ]
        .iter()
        .any(|prefix| head.starts_with(prefix))
    } else {
        head.starts_with('`') && head.contains("generated")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heads_split_into_kind_code_and_text() {
        assert_eq!(
            head_of("error[E0308]: mismatched types"),
            Some((
                true,
                Some("E0308".to_owned()),
                "mismatched types".to_owned()
            ))
        );
        assert_eq!(
            head_of("warning: unused variable: x"),
            Some((false, None, "unused variable: x".to_owned()))
        );
        assert_eq!(
            head_of("error: could not compile `dacc`"),
            Some((true, None, "could not compile `dacc`".to_owned()))
        );
        assert_eq!(head_of("errors are bad"), None);
    }

    #[test]
    fn spans_and_panic_places_are_read() {
        assert_eq!(
            span_of("--> src/lib.rs:5:18"),
            Some(("src/lib.rs".to_owned(), 5, 18))
        );
        assert_eq!(span_of("--> src/lib.rs"), None);
        assert_eq!(
            panic_place("thread 'tests::a' (115) panicked at src/lib.rs:10:9:"),
            Some("src/lib.rs:10:9".to_owned())
        );
    }

    #[test]
    fn ci_time_prefixes_are_stripped() {
        assert_eq!(
            strip_time("2026-10-31T12:34:56.1234567Z error[E0308]: mismatched types"),
            "error[E0308]: mismatched types"
        );
        assert_eq!(
            strip_time("2026-10-31 12:34:56 {\"reason\":\"build-finished\"}"),
            "{\"reason\":\"build-finished\"}"
        );
        assert_eq!(strip_time("2026-10-31T12:34:56Z"), "");
        // Не префикс времени — строка не тронута.
        assert_eq!(
            strip_time("5 |     let x: u32 = \"s\";"),
            "5 |     let x: u32 = \"s\";"
        );
        assert_eq!(strip_time("error[E0308]: x"), "error[E0308]: x");
    }

    #[test]
    fn cascade_and_summary_heads_are_derivative() {
        let none = None::<String>;
        assert!(derivative(
            true,
            &none,
            "",
            "could not compile `dacc` (bin) due to 2 previous errors"
        ));
        assert!(derivative(
            true,
            &none,
            "",
            "aborting due to 1 previous error"
        ));
        assert!(derivative(
            true,
            &none,
            "",
            "test failed, to rerun pass `--doc`"
        ));
        assert!(derivative(
            true,
            &none,
            "",
            "doctest failed, to rerun pass `--doc`"
        ));
        assert!(derivative(false, &none, "", "`spans` generated 1 warning"));
        // Корневые: с кодом, со спаном, с иным заголовком.
        assert!(!derivative(
            true,
            &Some("E0308".to_owned()),
            "",
            "mismatched types"
        ));
        assert!(!derivative(true, &none, "src/lib.rs", "could not compile"));
        assert!(!derivative(true, &none, "", "mismatched types"));
    }
}
