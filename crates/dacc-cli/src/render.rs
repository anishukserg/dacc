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

/// Первые `cap` элементов через `sep`; остальные — «and K more».
pub(crate) fn head_and_count(items: &[String], cap: usize, sep: &str) -> String {
    let mut text = items[..items.len().min(cap)].join(sep);
    if items.len() > cap {
        text.push_str(&format!("{sep}and {} more", items.len() - cap));
    }
    text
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
