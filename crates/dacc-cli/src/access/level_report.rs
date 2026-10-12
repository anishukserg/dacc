//! Требования уровней в отчёте `conformance` (ADR-2026-065, работа
//! w-level-executor): под строкой подсистемы с объявленным уровнем идут все
//! требования L1–L4 с отметкой ✓/✗ и причиной невыполненного. Таблицу и
//! проверки берёт [`crate::level`] — те же, что судит калитка, поэтому отчёт
//! и отказ не расходятся.

use super::form::json_string;
use crate::config::Config;
use crate::level::{self, Check, Level, Project, Verdict};
use std::path::Path;

/// Требования подсистемы и высший кумулятивно выполненный уровень.
pub(super) struct Report {
    declared: Level,
    verified: Level,
    verdicts: Vec<Verdict>,
}

/// Отчёт по подсистеме `subsystem` (нижний регистр) с объявленным `declared`.
pub(super) fn report(root: &Path, config: &Config, subsystem: &str, declared: Level) -> Report {
    let project = Project::new(root, config);
    let verdicts = level::evaluate(&project, subsystem);
    Report {
        declared,
        verified: level::verified(&verdicts),
        verdicts,
    }
}

impl Report {
    /// Строки текста: требования с отметкой и итог.
    pub(super) fn text(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .verdicts
            .iter()
            .map(|v| {
                let requirement = v.requirement;
                match &v.check {
                    Check::Met => format!(
                        "  ✓ {} {}: {}",
                        requirement.level.name(),
                        requirement.id,
                        requirement.what
                    ),
                    Check::Unmet(reason) => format!(
                        "  ✗ {} {}: {reason}",
                        requirement.level.name(),
                        requirement.id
                    ),
                }
            })
            .collect();
        let verdict = if self.verified >= self.declared {
            "the declaration holds"
        } else {
            "the declaration is not met"
        };
        out.push(format!(
            "  verified: {} of declared {} — {verdict}",
            self.verified.name(),
            self.declared.name()
        ));
        out
    }

    /// Поля JSON подсистемы: `, "verified": …, "requirements": […]`.
    pub(super) fn json(&self) -> String {
        let rows: Vec<String> = self
            .verdicts
            .iter()
            .map(|v| {
                let (met, reason) = match &v.check {
                    Check::Met => (true, "null".to_owned()),
                    Check::Unmet(reason) => (false, json_string(reason)),
                };
                format!(
                    "{{\"level\": {}, \"id\": {}, \"met\": {met}, \"required\": {}, \"reason\": {reason}}}",
                    json_string(v.requirement.level.name()),
                    json_string(v.requirement.id),
                    v.requirement.level <= self.declared
                )
            })
            .collect();
        format!(
            ", \"verified\": {}, \"requirements\": [{}]",
            json_string(self.verified.name()),
            rows.join(", ")
        )
    }
}
