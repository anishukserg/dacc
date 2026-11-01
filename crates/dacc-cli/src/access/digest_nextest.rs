//! Сторона nextest разбора журнала (решение 71, работа w-digest-nextest): вывод
//! `cargo nextest run`. Формы сняты с настоящих журналов AngaraBase и с
//! `cargo nextest run` 0.9.137.
//!
//! Прогон открыт заголовком `Nextest run ID … with nextest profile: …` (либо
//! строкой `Starting N tests across …`) и состоит из двух частей. Живая часть —
//! от заголовка до строки `Summary [ … ] N tests run: …`: строки состояния теста
//! `МЕТКА [ время ] (n/N) бинарь имя`, за упавшим идут блоки `stdout ───` и
//! `stderr ───` с отступом в четыре пробела. Итог — после Summary: те же строки
//! упавших повторены, а при `--failure-output final` блоки стоят только здесь.
//! Он кончается первой строкой, не принадлежащей nextest: `error: test run
//! failed`, `warning: N/M tests were not run …` — их судит основной разбор.
//!
//! Весь вывод между заголовком и Summary — вывод тестов, а не журнал компиляции:
//! заголовки `error[…]`, короткие строки диагностики, вложенный прогон libtest
//! и JSON cargo не судятся, как и внутри прогона libtest. Счёт берётся из
//! Summary (`P passed`, `S skipped`; остальные доли — провалы, в том числе
//! `timed out`); пропущенные кладутся в `ignored`, потому что nextest не
//! отличает игнорированные от отфильтрованных, и шедшими не считаются.
//!
//! Тест назван один раз ключом `бинарь имя`: итоговой строкой с номером `(n/N)`
//! служит последняя попытка, а промежуточные (`(─────)`, `TRY 1 FAIL`) и `SLOW`
//! не считаются. Причина — первое место паники в блоке stderr либо пометка
//! nextest `(test aborted with signal 6: SIGABRT)`, `(test timed out)`; без
//! блока причиной остаётся метка состояния (`TIMEOUT`, `SIGKILL`). Провал,
//! который насчитал Summary, а журнал не назвал, остаётся безымянным, но не
//! теряется. Прогон без Summary (убит, журнал обрезан) — ошибка сам по себе.
//!
//! Границы названы: с `--no-capture` вывод теста идёт живьём до строки состояния,
//! поэтому упавший назван без места паники; с `--no-output-indent` блоки итога
//! стоят без отступа, и собственная строка nextest в них неотличима от вывода
//! теста — строки `error: …` и `warning: …` в итоге заканчивают его.

use super::digest_parse::{Digest, Fail};
use super::digest_run::{Block, UNNAMED};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Вне прогона nextest.
    #[default]
    Idle,
    /// От заголовка до строки Summary.
    Live,
    /// После Summary: итог и блоки упавших.
    Recap,
}

/// Строка Summary: прошедшие, пропущенные и все прочие доли — провалы.
struct Summary {
    passed: usize,
    skipped: usize,
    failed: usize,
}

/// Упавший тест прогона: ключ `бинарь имя`, слово состояния и причина из блока.
struct Outcome {
    key: String,
    word: String,
    place: String,
    detail: String,
}

/// Счёт прогона, пока он идёт.
#[derive(Default)]
struct Run {
    /// Прошедшие по строкам живой части — запас, пока Summary не видели.
    passes: usize,
    failed: Vec<Outcome>,
    summary: Option<Summary>,
}

/// Сумма закрытых прогонов.
#[derive(Default)]
struct Total {
    passed: usize,
    skipped: usize,
    failed: Vec<Fail>,
    unfinished: usize,
    /// Прогоны, закрытые строкой Summary.
    summarized: usize,
    /// Хоть один прогон виден, закрыт он Summary или оборван: журнал nextest.
    seen: bool,
}

#[derive(PartialEq, Eq)]
enum Stream {
    Stdout,
    Other,
}

/// Блок упавшего теста: к чьей записи он относится, в какой он секции и что в
/// нём уже накоплено.
struct Open {
    key: String,
    stream: Stream,
    block: Block,
}

/// Разобранная строка состояния теста.
#[derive(Debug, PartialEq, Eq)]
struct Status {
    label: String,
    /// Итог теста: номер `(n/N)`. Промежуточная попытка и `SLOW` несут `(─────)`.
    counted: bool,
    key: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Kind {
    Pass,
    Fail,
    Other,
}

/// Состояние разбора вывода nextest.
#[derive(Default)]
pub(super) struct Nextest {
    phase: Phase,
    run: Run,
    open: Option<Open>,
    total: Total,
}

impl Nextest {
    /// Берёт строку, если она принадлежит прогону nextest; `false` — строка не
    /// его, её судит основной разбор.
    pub(super) fn take(&mut self, line: &str, digest: &mut Digest) -> bool {
        let trimmed = line.trim();
        if is_header(trimmed) {
            self.finish_run(digest);
            self.phase = Phase::Live;
            digest.understood = true;
            return true;
        }
        if self.phase == Phase::Idle {
            if is_starting(trimmed) {
                self.phase = Phase::Live;
                digest.understood = true;
                return true;
            }
            return false;
        }
        if is_starting(trimmed) {
            if self.phase == Phase::Recap {
                self.finish_run(digest);
                self.phase = Phase::Live;
            }
            digest.understood = true;
            return true;
        }
        if is_separator(trimmed) {
            self.close(digest);
            return true;
        }
        if let Some(summary) = summary_line(trimmed) {
            self.close(digest);
            self.run.summary = Some(summary);
            self.phase = Phase::Recap;
            digest.understood = true;
            return true;
        }
        if let Some(status) = status_line(line) {
            self.status(status, digest);
            return true;
        }
        if trimmed.starts_with("Cancelling due to") {
            self.close(digest);
            digest.suppressed += 1;
            return true;
        }
        if self.phase == Phase::Live {
            self.content(trimmed, digest);
            return true;
        }
        // Итог: блок упавшего идёт до первой собственной строки nextest, вне
        // блока — до первой строки без отступа.
        let ours = ["error: ", "warning: "]
            .iter()
            .any(|prefix| line.starts_with(prefix));
        let inside = if self.open.is_some() {
            !ours
        } else {
            trimmed.is_empty() || line.starts_with("  ")
        };
        if !inside {
            self.finish_run(digest);
            return false;
        }
        self.content(trimmed, digest);
        true
    }

    /// Итоговая строка теста: упавший записывается один раз, прошедший
    /// считается, промежуточная попытка сворачивается.
    fn status(&mut self, status: Status, digest: &mut Digest) {
        self.close(digest);
        if !status.counted {
            digest.suppressed += 1;
            return;
        }
        match kind(&status.label) {
            Kind::Pass if self.phase == Phase::Live => self.run.passes += 1,
            Kind::Pass | Kind::Other => digest.suppressed += 1,
            Kind::Fail => {
                if self.run.failed.iter().any(|known| known.key == status.key) {
                    // Итог повторяет строку живой части.
                    digest.suppressed += 1;
                } else {
                    self.run.failed.push(Outcome {
                        key: status.key.clone(),
                        word: status_word(&status.label).to_owned(),
                        place: String::new(),
                        detail: String::new(),
                    });
                }
                self.open = Some(Open {
                    block: Block::new(&status.key),
                    key: status.key,
                    stream: Stream::Other,
                });
            }
        }
    }

    /// Строка внутри прогона, не относящаяся к структуре nextest: вывод теста.
    /// В блоке упавшего секция stdout несёт протокол libtest, и от неё нужна
    /// только пометка nextest; секция stderr — паника и всё, что тест напечатал.
    fn content(&mut self, trimmed: &str, digest: &mut Digest) {
        if trimmed.is_empty() {
            return;
        }
        let Some(open) = self.open.as_mut() else {
            digest.suppressed += 1;
            return;
        };
        if let Some(stream) = stream_header(trimmed) {
            open.stream = stream;
            digest.suppressed += 1;
            return;
        }
        let note = note_of(trimmed);
        if open.stream == Stream::Stdout && note.is_none() {
            digest.suppressed += 1;
            return;
        }
        open.block.feed(note.unwrap_or(trimmed));
    }

    /// Закрывает блок: причина ложится в запись упавшего.
    fn close(&mut self, digest: &mut Digest) {
        let Some(open) = self.open.take() else {
            return;
        };
        digest.suppressed += open.block.rest;
        if let Some(fail) = open.block.finish() {
            if let Some(out) = self.run.failed.iter_mut().find(|out| out.key == open.key) {
                out.place = fail.place;
                out.detail = fail.detail;
            }
        }
    }

    /// Закрывает прогон: упавшие названных, недостающие по Summary безымянные.
    fn finish_run(&mut self, digest: &mut Digest) {
        if self.phase == Phase::Idle {
            return;
        }
        self.close(digest);
        self.total.seen = true;
        let run = std::mem::take(&mut self.run);
        let counted = match run.summary {
            Some(summary) => {
                self.total.summarized += 1;
                self.total.passed += summary.passed;
                self.total.skipped += summary.skipped;
                summary.failed
            }
            None => {
                self.total.passed += run.passes;
                self.total.unfinished += 1;
                0
            }
        };
        let named = run.failed.len();
        for out in run.failed {
            self.total.failed.push(Fail {
                detail: describe(&out.word, &out.detail),
                name: out.key,
                place: out.place,
            });
        }
        for _ in named..counted {
            self.total.failed.push(Fail {
                name: UNNAMED.to_owned(),
                place: String::new(),
                detail: "the Summary line counts it failed".to_owned(),
            });
        }
        self.phase = Phase::Idle;
    }

    /// Складывает счёт в digest; прогон, не закрытый Summary к концу журнала,
    /// становится ошибкой.
    pub(super) fn into_digest(mut self, digest: &mut Digest) {
        self.finish_run(digest);
        let Total {
            passed,
            skipped,
            failed,
            unfinished,
            summarized,
            seen,
        } = self.total;
        digest.nextest |= seen;
        digest.summaries += summarized;
        digest.passed += passed;
        digest.ignored += skipped;
        digest.skipped += skipped;
        digest.failed.extend(failed);
        for _ in 0..unfinished {
            digest.fold(
                true,
                None,
                String::new(),
                0,
                0,
                "a nextest run ended without a `Summary` line (nextest was killed or the log is cut)",
            );
        }
    }
}

/// Причина упавшего: слово состояния, если блок его не назвал.
fn describe(word: &str, detail: &str) -> String {
    if word == "FAIL" || detail.contains(word) {
        detail.to_owned()
    } else if detail.is_empty() {
        word.to_owned()
    } else {
        format!("{word}: {detail}")
    }
}

/// `Nextest run ID <uuid> with nextest profile: <имя>`.
fn is_header(trimmed: &str) -> bool {
    trimmed.starts_with("Nextest run ID ") && trimmed.contains(" with nextest profile: ")
}

/// `Starting N tests across M binaries (K tests skipped)`.
fn is_starting(trimmed: &str) -> bool {
    trimmed
        .strip_prefix("Starting ")
        .and_then(|rest| rest.split_once(' '))
        .is_some_and(|(count, rest)| {
            count.parse::<usize>().is_ok() && rest.starts_with("test") && rest.contains(" across ")
        })
}

/// Черта между блоками и итогом: ряд `─`.
fn is_separator(trimmed: &str) -> bool {
    trimmed.chars().count() >= 8 && trimmed.chars().all(|c| c == '─')
}

/// Заголовок секции блока: `stdout ───`, `stderr ───`, `output ───`, а с
/// `--no-output-indent` — `── stdout ──`.
fn stream_header(trimmed: &str) -> Option<Stream> {
    if !trimmed.contains('─') {
        return None;
    }
    match trimmed.trim_matches('─').trim() {
        "stdout" => Some(Stream::Stdout),
        "stderr" | "output" => Some(Stream::Other),
        _ => None,
    }
}

/// Пометка nextest в блоке: `(test aborted with signal 6: SIGABRT)`,
/// `(test timed out)`, `(test failed with exit code 3)` — без скобок.
fn note_of(trimmed: &str) -> Option<&str> {
    trimmed
        .strip_prefix("(test ")
        .and_then(|rest| rest.strip_suffix(')'))
        .map(|_| &trimmed[1..trimmed.len() - 1])
}

/// Слово состояния без номера попытки: `TRY 2 PASS` — `PASS`, `FLAKY 2/2` —
/// `FLAKY`.
fn status_word(label: &str) -> &str {
    let label = label
        .strip_prefix("TRY ")
        .and_then(|rest| rest.split_once(' '))
        .map_or(label, |(_, word)| word);
    label.split(' ').next().unwrap_or(label)
}

/// Исход, который называет слово: прошёл, не прошёл либо не итог. Незнакомое
/// слово с номером считается провалом: ложный провал виден сразу, ложный
/// зелёный — нет, а Summary сверяет число.
fn kind(label: &str) -> Kind {
    match status_word(label) {
        "PASS" | "LEAK" | "FLAKY" => Kind::Pass,
        "START" | "SLOW" | "SKIP" => Kind::Other,
        _ => Kind::Fail,
    }
}

/// Строка состояния теста: `МЕТКА [ время ] (n/N) бинарь имя`. Метка выровнена
/// по правому краю двенадцатого столбца (длиннее — с нуля): вывод теста с
/// отступом такой выровненной строкой не бывает.
fn status_line(line: &str) -> Option<Status> {
    let rest = line.trim_start_matches(' ');
    let indent = line.len() - rest.len();
    let (label, after) = rest.split_once(" [")?;
    let word_like = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || "/- ".contains(c);
    if !label.starts_with(|c: char| c.is_ascii_uppercase())
        || !label.chars().all(word_like)
        || indent + label.len() != 12.max(label.len())
    {
        return None;
    }
    let (time, after) = after.split_once("] ")?;
    if !time
        .chars()
        .all(|c| c.is_ascii_digit() || ".s> ".contains(c))
    {
        return None;
    }
    let (counter, name) = after.trim_start().strip_prefix('(')?.split_once(") ")?;
    if counter.trim().is_empty()
        || !counter
            .chars()
            .all(|c| c.is_ascii_digit() || "/ ─".contains(c))
    {
        return None;
    }
    // Ключ — `бинарь имя`: у теста без бинаря строка не от nextest.
    let name = name.trim();
    if !name.contains(' ') {
        return None;
    }
    Some(Status {
        label: label.to_owned(),
        counted: counter.contains('/'),
        key: name.to_owned(),
    })
}

/// `Summary [ 4.0s] 15 tests run: 6 passed (1 flaky), 8 failed, 1 timed out, 1
/// skipped` (при остановке на первом провале — `1/5 tests run`).
fn summary_line(trimmed: &str) -> Option<Summary> {
    let rest = trimmed.strip_prefix("Summary [")?;
    let (_, rest) = rest.split_once("] ")?;
    let (head, counts) = rest.split_once(" run: ")?;
    if !head.ends_with(" tests") && !head.ends_with(" test") {
        return None;
    }
    // Скобки при «passed» поясняют (flaky, leaky, slow), а не прибавляют.
    let mut depth = 0usize;
    let flat: String = counts
        .chars()
        .filter(|&c| {
            match c {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                _ => return depth == 0,
            }
            false
        })
        .collect();
    let mut summary = Summary {
        passed: 0,
        skipped: 0,
        failed: 0,
    };
    for part in flat.split(',') {
        let (count, word) = part.trim().split_once(' ')?;
        let count: usize = count.parse().ok()?;
        match word.trim() {
            "passed" => summary.passed += count,
            "skipped" => summary.skipped += count,
            _ => summary.failed += count,
        }
    }
    Some(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(line: &str) -> Option<(String, bool, String)> {
        status_line(line).map(|s| (s.label, s.counted, s.key))
    }

    #[test]
    fn status_lines_of_every_real_shape_are_read() {
        let pass =
            status("        PASS [   0.564s] ( 1/31) angarabase-server::golden_harness dml_plan");
        assert_eq!(
            pass,
            Some((
                "PASS".to_owned(),
                true,
                "angarabase-server::golden_harness dml_plan".to_owned()
            ))
        );
        // Попытка не последняя, SLOW, START: номера нет.
        for (line, label) in [
            (
                "  TRY 1 FAIL [   0.007s] (─────) probe tests::flaky",
                "TRY 1 FAIL",
            ),
            ("        SLOW [>  1.000s] (───) probe tests::sleeps", "SLOW"),
            (
                " TERMINATING [>  2.000s] (───) probe tests::sleeps",
                "TERMINATING",
            ),
        ] {
            let (found, counted, _) = status(line).expect(line);
            assert_eq!((found.as_str(), counted), (label, false), "{line}");
        }
        let start = status("       START [         ] (1/2) probe tests::boom_two");
        assert_eq!(start.map(|s| (s.0, s.1)), Some(("START".to_owned(), true)));
        // Метка длиннее двенадцати: без отступа.
        assert!(status("TRY 10 TRMNTG [>  2.000s] (─────) probe tests::sleeps").is_some());
        assert!(status(" TRY 10 TRMNTG [>  2.000s] (─────) probe tests::sleeps").is_none());
        assert!(status("   FLAKY 2/2 [   0.021s] ( 8/15) probe tests::flaky").is_some());
    }

    #[test]
    fn lines_that_only_resemble_a_status_line_are_not_one() {
        for line in [
            // Вывод теста с отступом в четыре пробела не выровнен по столбцу.
            "            PASS [   0.564s] ( 1/31) probe tests::a",
            "    PASS [   0.564s] ( 1/31) probe tests::a",
            // Метка не из прописных, время не время, номер не номер, имя без бинаря.
            "        pass [   0.564s] ( 1/31) probe tests::a",
            "        PAss [   0.564s] ( 1/31) probe tests::a",
            "          12 [   0.564s] ( 1/31) probe tests::a",
            "        PASS [   zzzzzz] ( 1/31) probe tests::a",
            "        PASS [   0.564s] ( x/31) probe tests::a",
            "        PASS [   0.564s] () probe tests::a",
            "        PASS [   0.564s] ( 1/31) onlyone",
            "        PASS [   0.564s] ( 1/31) ",
            "        PASS   0.564s  ( 1/31) probe tests::a",
            "Summary [   0.564s] 3 tests run: 3 passed",
            "",
        ] {
            assert_eq!(status(line), None, "{line:?}");
        }
    }

    #[test]
    fn words_are_sorted_into_pass_fail_and_not_a_result() {
        for label in ["PASS", "LEAK", "FLAKY 2/2", "TRY 2 PASS"] {
            assert_eq!(kind(label), Kind::Pass, "{label}");
        }
        for label in ["START", "SLOW", "SKIP"] {
            assert_eq!(kind(label), Kind::Other, "{label}");
        }
        for label in [
            "FAIL",
            "SIGABRT",
            "SIGKILL",
            "SIGSEGV",
            "SIGTERM",
            "TIMEOUT",
            "LEAK-FAIL",
            "ABORT",
            "EXECFAIL",
            "TRY 2 TMT",
            "TRY 2 SEGV",
            "TRY 1 FAIL",
            "NEWWORD",
        ] {
            assert_eq!(kind(label), Kind::Fail, "{label}");
        }
        assert_eq!(status_word("TRY 2 TMT"), "TMT");
        assert_eq!(status_word("FLAKY 2/2"), "FLAKY");
        assert_eq!(status_word("SIGABRT"), "SIGABRT");
    }

    fn counts(line: &str) -> Option<(usize, usize, usize)> {
        summary_line(line).map(|s| (s.passed, s.skipped, s.failed))
    }

    #[test]
    fn summaries_of_every_real_shape_are_counted() {
        assert_eq!(
            counts("Summary [   0.1s] 4 tests run: 4 passed, 0 skipped"),
            Some((4, 0, 0))
        );
        assert_eq!(
            counts("Summary [   0.1s] 1 test run: 1 passed, 2 skipped"),
            Some((1, 2, 0))
        );
        assert_eq!(
            counts("Summary [ 9.0s] 775 tests run: 773 passed (1 slow), 2 failed, 24 skipped"),
            Some((773, 24, 2))
        );
        assert_eq!(
            counts("Summary [ 4.0s] 15 tests run: 6 passed (1 flaky, 1 leaky), 8 failed, 1 timed out, 1 skipped"),
            Some((6, 1, 9))
        );
        assert_eq!(
            counts("Summary [ 0.0s] 1/5 tests run: 0 passed, 1 failed, 11 skipped"),
            Some((0, 11, 1))
        );
        assert_eq!(
            counts("Summary [ 0.0s] 0 tests run: 0 passed, 16 skipped"),
            Some((0, 16, 0))
        );
        // Не итог nextest.
        for line in [
            "Summary of the quarter",
            "Summary [ 0.0s] a lot of tests",
            "Summary [ 0.0s] 3 files run: 3 passed",
            "Summary [ 0.0s] 3 tests run: three passed",
        ] {
            assert_eq!(counts(line), None, "{line}");
        }
    }

    #[test]
    fn structure_lines_are_told_from_test_output() {
        assert!(is_header(
            "Nextest run ID e064f07a-fb0d with nextest profile: quiet"
        ));
        assert!(!is_header("Nextest run ID e064f07a-fb0d"));
        assert!(is_starting(
            "Starting 5003 tests across 102 binaries (94 tests skipped)"
        ));
        assert!(is_starting("Starting 1 test across 1 binary"));
        assert!(!is_starting("Starting the engine"));
        assert!(!is_starting("Starting x tests across y"));
        assert!(!is_starting("Starting 3 tests of the engine"));
        assert!(is_separator("────────────"));
        assert!(!is_separator("──"));
        assert!(!is_separator("── stdout ──"));
        assert!(matches!(stream_header("stdout ───"), Some(Stream::Stdout)));
        assert!(matches!(
            stream_header("── stdout ──"),
            Some(Stream::Stdout)
        ));
        assert!(matches!(stream_header("stderr ───"), Some(Stream::Other)));
        assert!(matches!(stream_header("output ───"), Some(Stream::Other)));
        assert!(stream_header("stdout").is_none());
        assert!(stream_header("other ───").is_none());
        assert_eq!(
            note_of("(test aborted with signal 6: SIGABRT)"),
            Some("test aborted with signal 6: SIGABRT")
        );
        assert_eq!(note_of("(test timed out)"), Some("test timed out"));
        assert_eq!(note_of("(a note)"), None);
        assert_eq!(note_of("(test timed out"), None);
    }

    /// Свидетельство прогона для калитки (w-gate-nextest): число прогонов,
    /// закрытых строкой Summary. Пустой прогон — свидетельство, оборванный и
    /// чужой вывод (справка cargo вместо nextest) — нет.
    #[test]
    fn only_a_run_closed_by_its_summary_is_evidence_that_the_tests_ran() {
        let summaries = |log: &str| super::super::digest_parse::parse(log).summaries;
        let empty = "    Starting 0 tests across 1 binary\n     Summary [   0.000s] 0 tests run: 0 passed, 0 skipped\n";
        assert_eq!(summaries(empty), 1);
        assert_eq!(summaries(&format!("{empty}{empty}")), 2);
        // Прогон открыт, итога нет: убит или журнал обрезан.
        assert_eq!(summaries("    Starting 3 tests across 1 binary\n"), 0);
        // Справка cargo, как её печатает подмена `nextest = [\"version\", \"--help\"]`.
        assert_eq!(
            summaries("Show version information\n\nUsage: cargo version [OPTIONS]\n"),
            0
        );
        // Строка итога вне прогона nextest (до заголовка) не считается.
        assert_eq!(
            summaries("     Summary [   0.000s] 0 tests run: 0 passed, 0 skipped\n"),
            0
        );
    }

    #[test]
    fn a_cause_names_the_state_word_only_when_the_block_did_not() {
        assert_eq!(describe("FAIL", "second panic"), "second panic");
        assert_eq!(describe("FAIL", ""), "");
        assert_eq!(
            describe("SIGKILL", "test aborted with signal 9: SIGKILL"),
            "test aborted with signal 9: SIGKILL"
        );
        assert_eq!(
            describe("TIMEOUT", "test timed out"),
            "TIMEOUT: test timed out"
        );
        assert_eq!(describe("TIMEOUT", ""), "TIMEOUT");
    }
}
