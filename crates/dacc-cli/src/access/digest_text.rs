//! Строковые формы журналов диагностики (решение 71): срез префикса времени
//! CI, заголовки error[…]/warning: (в том числе короткая форма
//! `--message-format=short`, где заголовок и спан — одна строка), спаны, места
//! паники, строки libtest и производные заголовки каскада. Один экземпляр на все формы — текстовый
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
        // Ровно один пробел-разделитель: отступ строки за ним — часть строки
        // (список `failures:` libtest узнаётся по отступу).
        return line[end..].strip_prefix(' ').unwrap_or(&line[end..]);
    }
    line
}

/// Срезает escape-последовательности ANSI (`CARGO_TERM_COLOR=always`, стоит в
/// стартовом workflow Rust на GitHub): цвет cargo — те же слова в обёртке
/// `ESC[…m`, и без среза заголовок `error[E0308]` в журнале не опознаётся.
/// Гиперссылки `ESC]8;;…` терминала срезаются так же.
pub(super) fn strip_ansi(line: &str) -> std::borrow::Cow<'_, str> {
    if !line.contains('\u{1b}') {
        return std::borrow::Cow::Borrowed(line);
    }
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.next() {
            // CSI: параметры, затем один итоговый байт 0x40–0x7E.
            Some('[') => {
                for n in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&n) {
                        break;
                    }
                }
            }
            // OSC: до BEL либо до ESC `\`.
            Some(']') => {
                while let Some(n) = chars.next() {
                    if n == '\u{7}' || (n == '\u{1b}' && chars.next().is_some()) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    std::borrow::Cow::Owned(out)
}

/// Строка журнала, очищенная до разбора: перерисовка полосы прогресса
/// (`CARGO_TERM_PROGRESS_WHEN=always`) склеивает кадры через `\r` в одну
/// физическую строку — настоящее содержимое идёт за последним `\r`; затем
/// срезаются escape-последовательности ANSI.
pub(super) fn clean_line(raw: &str) -> std::borrow::Cow<'_, str> {
    let last = raw.rsplit('\r').find(|part| !part.is_empty()).unwrap_or("");
    strip_ansi(last)
}

/// За словом cargo «test failed, to rerun» идёт «Caused by: process didn't exit
/// successfully»: бинарник не вышел как libtest (сигнал, `exit(1)`, таймаут).
/// Обычный провал тестов («exit status: 101») этого хвоста не имеет, как и вывод
/// дочернего cargo, чей тест просто упал. Возвращает строку о коде выхода.
pub(super) fn crash_detail(rest: &[&str]) -> Option<String> {
    let mut next = rest
        .iter()
        .map(|line| strip_time(&clean_line(line)).trim().to_owned())
        .filter(|line| !line.is_empty());
    (next.next().as_deref() == Some("Caused by:"))
        .then(|| next.next())
        .flatten()
        .filter(|line| line.contains("process didn't exit successfully"))
}

/// Есть ли за словом cargo хвост «Caused by: process didn't exit successfully».
pub(super) fn crash_follows(rest: &[&str]) -> bool {
    crash_detail(rest).is_some()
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

/// Короткая форма `--message-format=short`: `файл:строка:столбец: error[E0425]:
/// текст` — заголовок и главный спан в одной строке. Файл не содержит «: » и
/// похож на путь (точка, косая черта либо `<`), строка и столбец — числа: слова
/// перед номерами («assertion failed: src/a.rs:10:5: error: …»), время журнала
/// («12:30:45: error: …») и цитата в середине строки короткой формой не
/// считаются. Тот же вывод внутри прогона libtest или блока упавшего теста —
/// вывод теста, как и заголовок обычной формы: судит его вызывающий.
pub(super) fn short_head(trimmed: &str) -> Option<(bool, Option<String>, String, Span)> {
    trimmed.match_indices(": ").find_map(|(at, _)| {
        let (is_error, code, head) = head_of(&trimmed[at + 2..])?;
        let mut parts = trimmed[..at].rsplitn(3, ':');
        let column = parts.next()?.parse().ok()?;
        let line = parts.next()?.parse().ok()?;
        let file = parts
            .next()
            .filter(|file| !file.contains(": ") && file.contains(['.', '/', '\\', '<']))?;
        Some((is_error, code, head, (file.to_owned(), line, column)))
    })
}

/// Главный спан: файл, строка, столбец.
pub(super) type Span = (String, usize, usize);

/// Заголовок rendered без префикса «error[…]»/«warning:»: он свёрнут в поля.
/// Короткий rendered (`json-diagnostic-short`) несёт ещё и спан перед заголовком.
pub(super) fn strip_head(head: &str) -> String {
    let head = head.trim();
    match head_of(head).or_else(|| short_head(head).map(|(e, c, h, _)| (e, c, h))) {
        Some((_, _, head)) => head,
        None => head.to_owned(),
    }
}

/// ` --> файл:строка:столбец` — спан заголовка перед ним.
pub(super) fn span_of(trimmed: &str) -> Option<Span> {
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
    // Режим теста печатается суффиксом (`#[should_panic]`, doctest
    // `compile_fail` и `no_run`), заголовок блока и список `failures:` его не
    // несут: имя берётся без суффикса, иначе один тест считался бы дважды.
    let name = [" - should panic", " - compile fail", " - compile"]
        .iter()
        .find_map(|suffix| name.strip_suffix(suffix))
        .unwrap_or(name);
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

/// Строка статуса cargo: «Compiling имя vX», «Finished … target(s) in …»,
/// «Running unittests …», «Doc-tests имя». Чистая сборка не несёт ни ошибок,
/// ни тестов — без этих форм журнал успешного `cargo build` читался бы как
/// нераспознанный.
pub(super) fn cargo_status(trimmed: &str) -> bool {
    let Some((verb, rest)) = trimmed.split_once(' ') else {
        return false;
    };
    let rest = rest.trim_start();
    match verb {
        "Compiling" | "Checking" | "Documenting" | "Fresh" | "Dirty" => {
            // «имя vX.Y.Z (путь)»: версия — «v», число, точка, число.
            rest.split_whitespace().nth(1).is_some_and(|version| {
                version.strip_prefix('v').is_some_and(|number| {
                    number.split_once('.').is_some_and(|(major, minor)| {
                        !major.is_empty()
                            && major.bytes().all(|b| b.is_ascii_digit())
                            && minor.starts_with(|c: char| c.is_ascii_digit())
                    })
                })
            })
        }
        "Finished" => rest.contains("target(s) in"),
        // «Running unittests src/lib.rs (target/…)», «Running tests/x.rs (…)»,
        // «Running `target/debug/x`»: путь к собранному бинарнику обязателен,
        // иначе «Running `./deploy.sh`» из любого скрипта сходил бы за cargo.
        "Running" => {
            let binary = ["unittests ", "tests/", "benches/", "examples/"]
                .iter()
                .any(|start| rest.starts_with(start))
                && rest.ends_with(')');
            let direct = rest.starts_with('`')
                && rest.ends_with('`')
                && ["target/", "/debug/", "/release/"]
                    .iter()
                    .any(|part| rest.contains(part));
            binary || direct
        }
        // Имя крейта — одно слово.
        "Doc-tests" => rest.split_whitespace().count() == 1,
        _ => false,
    }
}

/// Заголовок прогона libtest: `running N test(s)`.
pub(super) fn run_header(trimmed: &str) -> bool {
    trimmed
        .strip_prefix("running ")
        .and_then(|rest| rest.split_once(' '))
        .is_some_and(|(count, noun)| {
            count.parse::<usize>().is_ok() && matches!(noun, "test" | "tests")
        })
}

/// Итог самого cargo, а не rustc или теста: на нём оборвано или проиграно целое
/// действие. Тест эти фразы в свой вывод не печатает.
pub(super) fn cargo_summary(head: &str) -> bool {
    let head = head.trim();
    [
        "could not compile",
        "test failed, to rerun",
        "doctest failed",
        "could not document",
        "the build failed",
        // nextest: итог прогона и команда сборки, на которой он споткнулся.
        "test run failed",
    ]
    .iter()
    .any(|prefix| head.starts_with(prefix))
        // «2 targets failed:» и «1 target failed:» — перечень целей, чей провал
        // уже назван выше.
        || head.ends_with(" targets failed:")
        || head.ends_with(" target failed:")
        || (head.starts_with("command `") && head.contains("` exited with code"))
}

/// Итог cargo, которым родитель сообщает, что бинарник вышел с ошибкой:
/// после него вывод принадлежит уже не прогону, а тому, что идёт дальше.
pub(super) fn run_closer(head: &str) -> bool {
    let head = head.trim();
    head.starts_with("test failed, to rerun") || head.starts_with("doctest failed")
}

/// Производный заголовок без кода и спана: каскад компилятора и итоги cargo.
/// Решение 71: производные не множат корневые причины — при корне в журнале
/// сворачиваются счётчиком, без корня сами служат свидетельством провала;
/// заголовок с кодом или спаном всегда корневой.
pub(super) fn derivative(is_error: bool, code: &Option<String>, file: &str, head: &str) -> bool {
    if code.is_some() || !file.is_empty() {
        return false;
    }
    let head = head.trim();
    if is_error {
        cargo_summary(head) || head.starts_with("aborting due to")
    } else {
        // «`имя` (lib) generated N warning» и «build failed, waiting for other
        // jobs to finish...» — слова cargo, а не предупреждения компилятора.
        (head.starts_with('`') && head.contains("generated"))
            || head.starts_with("build failed, waiting for other jobs")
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

    fn short(line: &str) -> Option<(bool, Option<String>, String, Span)> {
        short_head(line)
    }

    #[test]
    fn a_short_line_gives_kind_code_text_and_the_span() {
        assert_eq!(
            short("src/a.rs:10:5: error[E0425]: cannot find value `x` in this scope"),
            Some((
                true,
                Some("E0425".to_owned()),
                "cannot find value `x` in this scope".to_owned(),
                ("src/a.rs".to_owned(), 10, 5)
            ))
        );
        assert_eq!(
            short("src/a.rs:3:9: warning: unused variable: `x`: help: prefix it"),
            Some((
                false,
                None,
                "unused variable: `x`: help: prefix it".to_owned(),
                ("src/a.rs".to_owned(), 3, 9)
            ))
        );
        // Путь Windows несёт двоеточие и пробел, но не «: ».
        assert_eq!(
            short("C:\\Program Files\\p\\a.rs:1:2: error: boom").map(|found| found.3),
            Some(("C:\\Program Files\\p\\a.rs".to_owned(), 1, 2))
        );
    }

    #[test]
    fn text_that_is_not_a_short_line_gives_nothing() {
        for line in [
            "error[E0425]: cannot find value `x`",
            ":1:2: error: no file",
            "a.rs:x:2: error: no line",
            "a.rs:1:y: error: no column",
            "a.rs:1: error: no column at all",
            "a.rs:1:2: errors are bad",
            "a.rs:1:2: info: not a diagnostic",
            // Слова перед путём, время журнала, цитата.
            "assertion failed: src/a.rs:10:5: error: boom",
            "note: see src/a.rs:10:5: error[E0425]: quoted",
            "12:30:45: error: failed to connect",
            "thread 'main' panicked at src/a.rs:10:5:",
            "",
        ] {
            assert_eq!(short(line), None, "{line:?}");
        }
    }

    #[test]
    fn a_short_rendered_head_loses_its_span_prefix() {
        assert_eq!(
            strip_head("src/a.rs:10:5: error[E0425]: cannot find value `x`"),
            "cannot find value `x`"
        );
        assert_eq!(
            strip_head("error[E0425]: cannot find value `x`"),
            "cannot find value `x`"
        );
        assert_eq!(strip_head("  plain words  "), "plain words");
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
    fn ansi_sequences_are_stripped() {
        assert_eq!(
            strip_ansi(
                "\u{1b}[1m\u{1b}[91merror[E0308]\u{1b}[0m\u{1b}[1m: mismatched types\u{1b}[0m"
            ),
            "error[E0308]: mismatched types"
        );
        // Гиперссылка терминала: ссылка срезается, подпись остаётся.
        assert_eq!(
            strip_ansi("\u{1b}]8;;https://x.y\u{1b}\\link\u{1b}]8;;\u{1b}\\"),
            "link"
        );
        // Без escape строка не копируется.
        assert!(matches!(
            strip_ansi("plain"),
            std::borrow::Cow::Borrowed("plain")
        ));
    }

    #[test]
    fn a_crash_tail_needs_caused_by_and_the_exit_line() {
        let crash = [
            "",
            "Caused by:",
            "  process didn't exit successfully: `x` (signal: 6)",
        ];
        assert!(crash_follows(&crash));
        assert!(!crash_follows(&["", "error[E0308]: mismatched types"]));
        assert!(!crash_follows(&["Caused by:", "  something else"]));
        assert!(!crash_follows(&[]));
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
        assert!(derivative(
            false,
            &none,
            "",
            "build failed, waiting for other jobs to finish..."
        ));
        // Корневые: с кодом, со спаном, с иным заголовком.
        assert!(!derivative(
            true,
            &Some("E0308".to_owned()),
            "",
            "mismatched types"
        ));
        assert!(!derivative(true, &none, "src/lib.rs", "could not compile"));
        assert!(!derivative(true, &none, "", "mismatched types"));
        assert!(derivative(true, &none, "", "2 targets failed:"));
        assert!(derivative(true, &none, "", "1 target failed:"));
        // nextest: итог прогона и команда сборки, на которой он споткнулся.
        assert!(derivative(true, &none, "", "test run failed"));
        assert!(derivative(
            true,
            &none,
            "",
            "command `/t/bin/cargo test --no-run --message-format json` exited with code 101"
        ));
        // «no tests to run» — корень: nextest отказал пустому прогону.
        assert!(!derivative(true, &none, "", "no tests to run"));
        assert!(!derivative(true, &none, "", "command `x` printed text"));
    }

    #[test]
    fn cargo_status_and_run_headers_are_recognized() {
        assert!(cargo_status("Compiling probe v0.1.0 (/tmp/probe)"));
        assert!(cargo_status("Checking probe v0.1.0"));
        assert!(cargo_status(
            "Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s"
        ));
        assert!(cargo_status(
            "Running unittests src/lib.rs (target/debug/deps/probe-1af)"
        ));
        assert!(cargo_status("Doc-tests probe"));
        // Обычная речь с теми же словами — не статус cargo.
        assert!(!cargo_status("Running out of memory"));
        assert!(!cargo_status("Compiling the report"));
        assert!(!cargo_status("Finished"));
        assert!(run_header("running 2 tests"));
        assert!(run_header("running 1 test"));
        assert!(!run_header("running late"));
    }
}
