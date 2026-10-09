//! Шаги 4, 5 и 6 калитки: свежесть порождаемых файлов. Все сверяют закоммиченный
//! файл дерева с выводом генератора в самом процессе — та же сверка, что в
//! `emit all --check`, `emit workspace --check` и `emit rules --check`. Нет файла — у шага нет
//! предмета: он называется невыполненным, чтобы проект, не заводивший файл, не
//! отказывал калитке.

use super::{Fail, Gate};
use crate::{code, rules_emit};
use std::fs;

impl Gate {
    /// Шаг 4: `AGENTS.md` дерева совпадает с выводом генератора `emit all`;
    /// генератор берёт настройку проверяемого дерева.
    pub(super) fn directives(&mut self) -> Result<(), Fail> {
        let path = self.tree.join("AGENTS.md");
        if !path.is_file() {
            println!("directives: no AGENTS.md in the tree — step not run");
            self.skipped.push("directives");
            return Ok(());
        }
        // Нечитаемый файл сверяется как пустой, как в `emit all --check`.
        let committed = fs::read_to_string(&path).unwrap_or_default();
        if committed != crate::access::directives(&self.config) {
            return Err(Fail {
                step: "directives: AGENTS.md is stale — run cargo dacc emit all".to_owned(),
                refusal: code::DIRECTIVES_STALE,
                exit_code: 1,
            });
        }
        self.passed += 1;
        Ok(())
    }

    /// Шаг 5: снимок рабочего пространства совпадает со свежим порождением
    /// `emit workspace` (решение 56). Порождение — `cargo metadata` без сети
    /// из самого дерева; его сбой — отказ шага, а не пропуск.
    pub(super) fn workspace(&mut self) -> Result<(), Fail> {
        let path = crate::workspace::path(&self.tree, &self.config);
        let shown = format!("{}/{}", self.config.doc, crate::workspace::FILE);
        if !path.is_file() {
            println!("workspace: no {shown} in the tree — step not run");
            self.skipped.push("workspace");
            return Ok(());
        }
        let fresh = crate::workspace::render(&self.tree).map_err(|problem| Fail {
            step: format!("workspace: {problem}"),
            refusal: code::WORKSPACE_NOT_READ,
            exit_code: 1,
        })?;
        if fs::read_to_string(&path).unwrap_or_default() != fresh {
            return Err(Fail {
                step: format!("workspace: {shown} is stale — run cargo dacc emit workspace"),
                refusal: code::WORKSPACE_STALE,
                exit_code: 1,
            });
        }
        self.passed += 1;
        Ok(())
    }

    /// Шаг 6: проекции правил о форме дерева — `dacc.rules` в корне и
    /// `dacc.allow` в каждом члене — совпадают со свежим порождением
    /// `emit rules`. Нет ни `dacc.rules`, ни записей правил — у шага нет
    /// предмета; записи без проекции — устаревшие проекции.
    pub(super) fn rules_projections(&mut self) -> Result<(), Fail> {
        const STEP: &str = "rules projections";
        let has_file = self.tree.join(rules_emit::RULES_FILE).is_file();
        let has_records = fs::read_dir(self.tree.join(&self.config.doc).join("rule"))
            .is_ok_and(|mut records| records.next().is_some());
        if !has_file && !has_records {
            println!("{STEP}: no dacc.rules and no rule records in the tree — step not run");
            self.skipped.push(STEP);
            return Ok(());
        }
        let step = |text: String| format!("{STEP}: {text}");
        let fresh =
            rules_emit::render(&self.tree, &self.config).map_err(|(refusal, text)| Fail {
                step: step(text),
                refusal,
                exit_code: 1,
            })?;
        let stale = rules_emit::stale(&self.tree, &fresh);
        if !stale.is_empty() {
            return Err(Fail {
                step: step(rules_emit::stale_message(&stale)),
                refusal: code::RULES_STALE,
                exit_code: 1,
            });
        }
        self.passed += 1;
        Ok(())
    }
}
