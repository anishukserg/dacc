//! Шаги 4 и 5 калитки: свежесть порождаемых файлов. Оба сверяют закоммиченный
//! файл дерева с выводом генератора в самом процессе — та же сверка, что в
//! `emit all --check` и `emit workspace --check`. Нет файла — у шага нет
//! предмета: он называется невыполненным, чтобы проект, не заводивший файл, не
//! отказывал калитке.

use super::{fail, Fail, Gate};
use crate::code;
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
            return Err(fail(
                "directives: AGENTS.md is stale — run cargo dacc emit all",
            ));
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
}
