//! Шаг калитки «уровни» (решение 65, работа w-level-executor): запись
//! `level!`, чей объявленный уровень имеет невыполненное требование, —
//! отказ `level-unmet`. Объявление не провозглашается, а проверяется.
//!
//! Требования кумулятивны (L3 включает L1 и L2) и берутся из таблицы
//! [`crate::level::REQUIREMENTS`] — той же, что печатает `conformance`.
//! Шаг судит дерево целиком, без часов и процессов, поэтому он о форме.
//! Нет записей `level!` — у шага нет предмета, он называется невыполненным.
//! Запись, которую не разобрать, — отказ: молчаливый пропуск открыл бы обход.

use super::{fail, Fail, Gate};
use crate::code;
use crate::level::{self, Check, Project};

impl Gate {
    /// Шаг «уровни»: каждое невыполненное требование объявленного уровня —
    /// строкой перечня; отказ называет подсистему, уровень и первое из них.
    #[dacc_derive::governed_by("adr-2026-065")]
    pub(super) fn levels(&mut self) -> Result<(), Fail> {
        let declared = level::read_all(&self.tree, &self.config)
            .map_err(|problem| fail(format!("levels: {problem}")))?;
        if declared.is_empty() {
            println!("levels: no level records in the tree — step not run");
            self.skipped.push("levels");
            return Ok(());
        }
        let project = Project::new(&self.tree, &self.config);
        let mut first: Option<String> = None;
        let mut count = 0;
        for record in &declared {
            for verdict in level::evaluate(&project, &record.subsystem) {
                let Check::Unmet(reason) = verdict.check else {
                    continue;
                };
                if verdict.requirement.level > record.level {
                    continue;
                }
                let id = verdict.requirement.id;
                println!(
                    "  levels {}: {} declares {}, {id} unmet: {reason}",
                    record.id,
                    record.subsystem,
                    record.level.name()
                );
                if first.is_none() {
                    first = Some(format!(
                        "levels: {} declares {} but {id} is unmet: {reason}",
                        record.subsystem,
                        record.level.name()
                    ));
                }
                count += 1;
            }
        }
        let Some(first) = first else {
            self.passed += 1;
            return Ok(());
        };
        let more = match count - 1 {
            0 => String::new(),
            n => format!(" (and {n} more)"),
        };
        Err(Fail {
            step: format!("{first}{more}"),
            refusal: code::LEVEL_UNMET,
            exit_code: 1,
        })
    }
}
