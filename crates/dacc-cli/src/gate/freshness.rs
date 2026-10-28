//! Шаги 4, 5, 6 и 7 калитки: свежесть порождаемых файлов. Все сверяют закоммиченный
//! файл дерева с выводом генератора в самом процессе — та же сверка, что в
//! `emit all --check`, `emit workspace --check`, `emit rules --check` и
//! `emit changelog --check`. Нет файла — у шага нет предмета: он называется
//! невыполненным, чтобы проект, не заводивший файл, не отказывал калитке.

use super::{Fail, Gate};
use crate::config::Config;
use crate::{changelog_emit, code, rules_emit};
use std::fs;
use std::path::Path;

/// Исход проверки свежести: файл сошёлся с порождением либо у проверки нет предмета; во втором
/// случае строка называет, чего в дереве нет, — калитка печатает её и записывает шаг невыполненным.
pub(crate) enum Freshness {
    Fresh,
    NoSubject(String),
}

/// Шаг 5: снимок рабочего пространства совпадает со свежим порождением `emit workspace`
/// (решение 56). Порождение — `cargo metadata` без сети из самого дерева; его сбой — отказ, а не
/// пропуск. Общая часть шага калитки и `cargo dacc rules`.
pub(crate) fn workspace_fresh(tree: &Path, config: &Config) -> Result<Freshness, Fail> {
    let path = crate::workspace::path(tree, config);
    let shown = format!("{}/{}", config.doc, crate::workspace::FILE);
    if !path.is_file() {
        return Ok(Freshness::NoSubject(format!(
            "workspace: no {shown} in the tree — step not run"
        )));
    }
    let fresh = crate::workspace::render(tree).map_err(|problem| Fail {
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
    Ok(Freshness::Fresh)
}

/// Имя шага проекций правил в перечне невыполненных и в тексте отказа.
const PROJECTIONS: &str = "rules projections";

/// Шаг 6: проекции правил о форме дерева — `dacc.rules` в корне и `dacc.allow` в каждом члене —
/// совпадают со свежим порождением `emit rules`. Нет ни `dacc.rules`, ни записей правил — у шага
/// нет предмета; записи без проекции — устаревшие проекции. Общая часть шага калитки и
/// `cargo dacc rules`.
pub(crate) fn projections_fresh(tree: &Path, config: &Config) -> Result<Freshness, Fail> {
    let has_file = tree.join(rules_emit::RULES_FILE).is_file();
    let has_records = fs::read_dir(tree.join(&config.doc).join("rule"))
        .is_ok_and(|mut records| records.next().is_some());
    if !has_file && !has_records {
        return Ok(Freshness::NoSubject(format!(
            "{PROJECTIONS}: no dacc.rules and no rule records in the tree — step not run"
        )));
    }
    let step = |text: String| format!("{PROJECTIONS}: {text}");
    let fresh = rules_emit::render(tree, config).map_err(|(refusal, text)| Fail {
        step: step(text),
        refusal,
        exit_code: 1,
    })?;
    let stale = rules_emit::stale(tree, &fresh);
    if !stale.is_empty() {
        return Err(Fail {
            step: step(rules_emit::stale_message(&stale)),
            refusal: code::RULES_STALE,
            exit_code: 1,
        });
    }
    Ok(Freshness::Fresh)
}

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

    /// Шаг 5: см. [`workspace_fresh`].
    pub(super) fn workspace(&mut self) -> Result<(), Fail> {
        let outcome = workspace_fresh(&self.tree, &self.config)?;
        self.settle("workspace", outcome);
        Ok(())
    }

    /// Шаг 6: см. [`projections_fresh`].
    pub(super) fn rules_projections(&mut self) -> Result<(), Fail> {
        let outcome = projections_fresh(&self.tree, &self.config)?;
        self.settle(PROJECTIONS, outcome);
        Ok(())
    }

    /// Исход шага свежести в счёте калитки: пройден, либо без предмета — строка печатается, шаг
    /// записывается невыполненным.
    fn settle(&mut self, step: &'static str, outcome: Freshness) {
        match outcome {
            Freshness::Fresh => self.passed += 1,
            Freshness::NoSubject(line) => {
                println!("{line}");
                self.skipped.push(step);
            }
        }
    }

    /// Шаг 7: размеченные блоки Upgrade notes в `CHANGELOG.md` дерева совпадают
    /// с порождением `emit changelog` из записей `upgrade!`; выпуск записей без
    /// блока и негодные метки — отказ с кодом `changelog-block`. Нет файла или
    /// меток — у шага нет предмета.
    pub(super) fn changelog(&mut self) -> Result<(), Fail> {
        const STEP: &str = "changelog";
        let step = |text: String| format!("{STEP}: {text}");
        let notes =
            changelog_emit::fresh(&self.tree, &self.config).map_err(|(refusal, text)| Fail {
                step: step(text),
                refusal,
                exit_code: 1,
            })?;
        let Some(notes) = notes else {
            println!(
                "{STEP}: no marked upgrade-notes block in {} — step not run",
                changelog_emit::FILE
            );
            self.skipped.push(STEP);
            return Ok(());
        };
        if notes.stale() {
            return Err(Fail {
                step: step(format!(
                    "{} is stale — run cargo dacc emit changelog",
                    changelog_emit::FILE
                )),
                refusal: code::CHANGELOG_STALE,
                exit_code: 1,
            });
        }
        self.passed += 1;
        Ok(())
    }
}
