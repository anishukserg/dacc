//! Вид отказа для агента (ADR-2026-064): причина, строки журнала, `fix:`,
//! `next:` и в конце — строка вердикта прежнего формата. Один помощник на
//! команды commit, work, slice, journal и gate.

use crate::hint;

/// Отказ команды, готовый к печати.
pub(crate) struct Report<'a> {
    /// Начало строки вердикта: `WORK REFUSED`, `COMMIT REFUSED`.
    verdict: &'a str,
    code: &'a str,
    reason: &'a str,
    /// Строки журнала, относящиеся к причине.
    evidence: &'a [String],
    /// Строка о полном журнале, если он записан в файл.
    footer: Option<String>,
    fix: Option<String>,
}

impl<'a> Report<'a> {
    /// Отказ с исправлением из таблицы подсказок по коду.
    pub(crate) fn new(verdict: &'a str, code: &'a str, reason: &'a str) -> Report<'a> {
        Report {
            verdict,
            code,
            reason,
            evidence: &[],
            footer: None,
            fix: hint::fix(code, reason),
        }
    }

    pub(crate) fn evidence(mut self, lines: &'a [String]) -> Self {
        self.evidence = lines;
        self
    }

    pub(crate) fn footer(mut self, line: Option<String>) -> Self {
        self.footer = line;
        self
    }

    /// Вывод: `cause:` и строки журнала (если они есть), `fix:`, вердикт
    /// последней строкой.
    pub(crate) fn text(&self) -> String {
        let mut out = String::new();
        if !self.evidence.is_empty() {
            out.push_str(&format!("cause: {}\n", self.reason));
            for line in self.evidence {
                out.push_str(line);
                out.push('\n');
            }
        }
        if let Some(footer) = &self.footer {
            out.push_str(footer);
            out.push('\n');
        }
        if let Some(fix) = &self.fix {
            out.push_str(&format!("fix: {fix}\n"));
        }
        out.push_str(&format!(
            "{}: {} [{}]\n",
            self.verdict, self.reason, self.code
        ));
        out
    }
}

/// Строка `fix:` для отказа калитки; `None`, если исправления нет.
pub(crate) fn fix_line(code: &str, reason: &str) -> Option<String> {
    hint::fix(code, reason).map(|fix| format!("fix: {fix}"))
}

/// Первые `cap` элементов через `sep`; если есть остальные, к тексту добавляется хвост `tail(K)` о
/// числе K остальных — вместе с его разделителем: хвосты ответов различаются и текстом, и
/// разделителем ([`and_more`], [`plus_more`], «{sep}and K more» у [`head_and_count`]).
pub(crate) fn head_and_more<S: AsRef<str>>(
    items: &[S],
    cap: usize,
    sep: &str,
    tail: impl FnOnce(usize) -> String,
) -> String {
    let shown = items.len().min(cap);
    let mut text = items[..shown]
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<&str>>()
        .join(sep);
    if items.len() > shown {
        text.push_str(&tail(items.len() - shown));
    }
    text
}

/// Первые `cap` элементов через `sep`; остальные — «and K more» через тот же разделитель.
pub(crate) fn head_and_count(items: &[String], cap: usize, sep: &str) -> String {
    head_and_more(items, cap, sep, |rest| format!("{sep}and {rest} more"))
}

/// Хвост « and K more» — через пробел, без запятой.
pub(crate) fn and_more(rest: usize) -> String {
    format!(" and {rest} more")
}

/// Хвост «, +K more» — через запятую.
pub(crate) fn plus_more(rest: usize) -> String {
    format!(", +{rest} more")
}

/// Первая причина и число остальных: «first (and K more)»; остальных нет — сама причина.
pub(crate) fn with_more(first: &str, rest: usize) -> String {
    if rest > 0 {
        format!("{first} (and {rest} more)")
    } else {
        first.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_names_the_first_items_and_counts_the_rest() {
        let items: Vec<String> = (1..=5).map(|n| n.to_string()).collect();
        assert_eq!(head_and_count(&items, 3, ", "), "1, 2, 3, and 2 more");
        assert_eq!(head_and_count(&items[..3], 3, ", "), "1, 2, 3");
    }

    /// Хвосты ответов: текст и разделитель задаёт вызывающий, число остальных — функция.
    #[test]
    fn the_tails_differ_in_text_and_separator() {
        let items: Vec<String> = (1..=5).map(|n| n.to_string()).collect();
        assert_eq!(head_and_more(&items, 2, ", ", and_more), "1, 2 and 3 more");
        assert_eq!(head_and_more(&items, 2, "; ", plus_more), "1; 2, +3 more");
        let lines = ["a\n", "b\n", "c\n"];
        assert_eq!(
            head_and_more(&lines, 2, "", |rest| format!("and {rest} more\n")),
            "a\nb\nand 1 more\n"
        );
        assert_eq!(head_and_more(&items, 9, ", ", and_more), "1, 2, 3, 4, 5");
        assert_eq!(with_more("x", 0), "x");
        assert_eq!(with_more("x", 2), "x (and 2 more)");
    }

    /// Порядок вывода: причина, журнал, исправление, вердикт последней строкой.
    #[test]
    fn verdict_is_the_last_line_after_cause_log_and_fix() {
        let lines = vec!["GATE FAIL: x [workspace-stale]".to_owned()];
        let text = Report::new("COMMIT REFUSED", "workspace-stale", "x")
            .evidence(&lines)
            .footer(Some("full output: /tmp/log".to_owned()))
            .text();
        assert_eq!(
            text,
            "cause: x\nGATE FAIL: x [workspace-stale]\nfull output: /tmp/log\nfix: cargo dacc emit workspace, and name the regenerated file among the commit paths\nCOMMIT REFUSED: x [workspace-stale]\n"
        );
        let plain = Report::new("WORK REFUSED", "commit-failed", "y").text();
        assert_eq!(plain, "WORK REFUSED: y [commit-failed]\n");
    }
}
