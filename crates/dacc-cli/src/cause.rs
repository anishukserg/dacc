//! Причина отказа из вывода хуков (ADR-2026-064): последняя строка
//! `GATE FAIL: …` калитки или строки `  - [код] …` проверки сообщения. Коммит
//! ставит найденное в вердикт вместо общего «see the output».

use crate::code::{self, Code};

/// Сколько строк журнала показывать вместе с причиной.
pub(crate) const EVIDENCE_LINES: usize = 10;

/// Сколько из них оставлено строкам, не относящимся к digest, — последним: там
/// `GATE FAIL` и причина.
const OTHER_LINES: usize = 3;

/// Причина отказа хука: код и текст.
pub(crate) struct Cause {
    pub(crate) code: Code,
    pub(crate) reason: String,
}

/// Строка `GATE FAIL: <шаг> [<код>]` → шаг и код из реестра, если он назван.
pub(crate) fn gate_fail(line: &str) -> Option<(String, Option<Code>)> {
    let body = line.strip_prefix("GATE FAIL: ")?.trim_end();
    let named = body
        .strip_suffix(']')
        .and_then(|head| head.rsplit_once(" ["))
        .and_then(|(step, name)| Some((step, code::find(name)?)));
    Some(match named {
        Some((step, code)) => (step.to_owned(), Some(code)),
        None => (body.to_owned(), None),
    })
}

/// Строка `  - [код] текст` из отчёта проверки сообщения.
pub(crate) fn problem(line: &str) -> Option<(Code, String)> {
    let (name, text) = line.strip_prefix("  - [")?.split_once("] ")?;
    Some((code::find(name)?, text.trim().to_owned()))
}

/// Причина отказа хука: последняя строка калитки, иначе первая причина
/// проверки сообщения; `None` — в выводе нет ни той, ни другой.
pub(crate) fn from_output(text: &str) -> Option<Cause> {
    if let Some((step, named)) = text.lines().rev().find_map(gate_fail) {
        return Some(Cause {
            code: named.unwrap_or(code::COMMIT_FAILED),
            reason: step,
        });
    }
    let mut problems = text.lines().filter_map(problem);
    let (code, reason) = problems.next()?;
    let more = problems.count();
    let reason = if more > 0 {
        format!("{reason} (and {more} more)")
    } else {
        reason
    };
    Some(Cause { code, reason })
}

/// Строки вывода, относящиеся к причине отказа: не больше [`EVIDENCE_LINES`]
/// последних. Строки `fix:` и `next:` печатает сам инструмент.
pub(crate) fn evidence(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| is_refusal_line(line))
        .filter(|line| !line.starts_with("fix: ") && !line.starts_with("next: "))
        .collect();
    // Digest печатает различные ошибки в порядке появления, корень первым, и
    // последние десять строк выбросили бы его при большом числе ошибок. Строки
    // digest берутся с начала, остальные (`GATE FAIL`, `FAILED`, проблемы
    // сообщения) — с конца; порядок вывода сохраняется.
    let digest: Vec<usize> = (0..lines.len())
        .filter(|&at| is_digest_line(lines[at]))
        .collect();
    let others: Vec<usize> = (0..lines.len())
        .filter(|&at| !is_digest_line(lines[at]))
        .collect();
    // Последним строкам калитки — не меньше `OTHER_LINES` мест (или сколько их
    // есть), остальное — digest; без строк digest выходят прежние последние
    // десять.
    let digest_take = digest
        .len()
        .min(EVIDENCE_LINES - OTHER_LINES.min(others.len()));
    let others_take = others.len().min(EVIDENCE_LINES - digest_take);
    let mut keep: Vec<usize> = digest[..digest_take].to_vec();
    keep.extend(&others[others.len() - others_take..]);
    keep.sort_unstable();
    keep.into_iter().map(|at| lines[at].to_owned()).collect()
}

/// Строка журнала, которую стоит показать при отказе.
fn is_refusal_line(line: &str) -> bool {
    ["GATE FAIL", "SELFTEST FAIL", "refused", "FAILED"]
        .iter()
        .any(|marker| line.contains(marker))
        || line.starts_with("  - ")
        || has_error_marker(line)
        || is_digest_line(line)
}

/// Строка digest ридера (решение 71, w-gate-diag), которым калитка показывает
/// отказ шага: `error[E0308] src/lib.rs:5 …` — различная ошибка с кодом и
/// спаном, `failed tests::имя at …` — упавший тест. Предупреждения digest не
/// относятся к причине отказа.
fn is_digest_line(line: &str) -> bool {
    line.strip_prefix("error[")
        .is_some_and(|rest| rest.split_once("] ").is_some())
        || line.starts_with("failed ")
}

/// `error:` или `error[E0000]:` в строке.
fn has_error_marker(line: &str) -> bool {
    line.match_indices("error").any(|(at, _)| {
        let rest = &line[at + "error".len()..];
        rest.starts_with(':')
            || rest
                .strip_prefix("[E")
                .and_then(|rest| rest.split_once("]:"))
                .is_some_and(|(digits, _)| {
                    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_lines_are_recognised() {
        for line in [
            "GATE FAIL: cargo clippy -D warnings (code 101)",
            "msg-check: message refused (commit rules):",
            "  - subject ends with a period",
            "error[E0308]: mismatched types",
            "error: could not compile",
            "test attacks::e1 ... FAILED",
            "error[E0308] src/lib.rs:5 mismatched types",
            "error[-] a libtest run ended without a `test result:` summary",
            "failed tests::boom at src/lib.rs:9:5 — assertion failed",
        ] {
            assert!(is_refusal_line(line), "{line}");
        }
        for line in [
            "Compiling dacc-core",
            "warning: unused",
            "errors are fine",
            "warning[unused_variables] src/a.rs:3 unused variable: `x`",
            "passed 1, ignored 0, suppressed 3 of 9 lines in 1 file",
        ] {
            assert!(!is_refusal_line(line), "{line}");
        }
    }

    #[test]
    fn the_root_of_a_long_digest_is_not_pushed_out_of_the_evidence() {
        // Двенадцать различных ошибок, корень первым, затем строка калитки.
        let mut text = String::from("error[E0425] src/lib.rs:4 cannot find type `Missing`\n");
        for line in 100..111 {
            text.push_str(&format!(
                "error[E0308] src/lib.rs:{line} mismatched types\n"
            ));
        }
        text.push_str("GATE FAIL: cargo clippy -D warnings (code 101) [step-failed]\n");
        let shown = evidence(&text);
        assert_eq!(shown.len(), EVIDENCE_LINES);
        assert_eq!(
            shown[0],
            "error[E0425] src/lib.rs:4 cannot find type `Missing`"
        );
        assert!(shown
            .last()
            .is_some_and(|line| line.starts_with("GATE FAIL")));
        // Короткий вывод не режется и порядка не меняет.
        let short = "msg\nerror[E0308] src/lib.rs:2 mismatched types\nGATE FAIL: x [step-failed]\n";
        assert_eq!(evidence(short).len(), 2);
    }

    #[test]
    fn gate_line_gives_step_and_registered_code() {
        let (step, named) =
            gate_fail("GATE FAIL: workspace: doc/workspace.tsv is stale [workspace-stale]")
                .expect("строка калитки");
        assert_eq!(step, "workspace: doc/workspace.tsv is stale");
        assert_eq!(named, Some(code::WORKSPACE_STALE));
        let (step, named) = gate_fail("GATE FAIL: odd [not-a-code]").expect("строка калитки");
        assert_eq!((step.as_str(), named), ("odd [not-a-code]", None));
        assert!(gate_fail("GATE OK (3 of 4)").is_none());
    }

    #[test]
    fn cause_prefers_the_gate_and_names_the_first_problem() {
        let gate = "msg\nGATE FAIL: attacks passed 40 at floor 42 [step-failed]\n";
        let cause = from_output(gate).expect("причина калитки");
        assert_eq!(cause.code, code::STEP_FAILED);
        assert_eq!(cause.reason, "attacks passed 40 at floor 42");
        let problems = "msg-check: message refused (r):\n  - [loosening-unstated] a\n  - [subject-form-invalid] b\n";
        let cause = from_output(problems).expect("причина сообщения");
        assert_eq!(cause.code, code::LOOSENING_UNSTATED);
        assert_eq!(cause.reason, "a (and 1 more)");
        assert!(from_output("nothing useful\n").is_none());
    }
}
