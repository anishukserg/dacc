//! Шаги 4, 5, 6 и 7 калитки: свежесть порождаемых файлов. Все сверяют закоммиченный
//! файл дерева с выводом генератора в самом процессе — та же сверка, что в
//! `emit all --check`, `emit workspace --check`, `emit rules --check` и
//! `emit changelog --check`; `emit all --check` зовёт эти же функции
//! ([`directives_fresh`], [`workspace_fresh`], [`projections_fresh`],
//! [`changelog_fresh`]) и собирает отказы всех четырёх. Нет файла — у шага нет
//! предмета: он называется невыполненным, чтобы проект, не заводивший файл, не
//! отказывал калитке.
//!
//! Так же называется невыполненным шаг дерева, закрепление которого старше
//! инструмента (ADR-2026-076, работа w-tool-tree-compat): порождённые файлы такого
//! дерева читает закреплённая сборка, их форма могла измениться, и вывод генератора
//! инструмента новее — не мера их свежести. Причина названа в строке шага. Это не
//! ослабление: когда закрепление поднято, шаги судят снова.

use super::{Fail, Gate};
use crate::config::Config;
use crate::{changelog_emit, code, rules_emit, version};
use std::fs;
use std::path::Path;

/// Отказ шага `name`: генератор не отработал, причина названа в строке шага.
fn refused(name: &str, (refusal, text): (code::Code, String)) -> Fail {
    Fail {
        step: format!("{name}: {text}"),
        refusal,
        exit_code: 1,
    }
}

/// Исход проверки свежести: файл сошёлся с порождением либо у проверки нет предмета; во втором
/// случае строка называет, чего в дереве нет, — калитка печатает её и записывает шаг невыполненным.
pub(crate) enum Freshness {
    Fresh,
    NoSubject(String),
}

/// Шаг без предмета, если порождённые файлы `tree` ведёт версия закрепления (дерево старше
/// инструмента); строка называет шаг, обе версии и то, что шаг не запускался.
fn led_by_pin(tree: &Path, step: &str) -> Option<Freshness> {
    let pinned = version::older_tree(tree)?;
    Some(Freshness::NoSubject(format!(
        "{step}: the generated files {} — step not run",
        pinned.follows()
    )))
}

/// Имя шага директив в перечне невыполненных и в тексте отказа; тем же именем зовёт его `regen`.
pub(crate) const DIRECTIVES: &str = "directives";

/// Имя шага снимка рабочего пространства в перечне невыполненных и в тексте отказа.
pub(crate) const WORKSPACE: &str = "workspace";

/// Шаг 5: снимок рабочего пространства совпадает со свежим порождением `emit workspace`
/// (решение 56). Порождение — `cargo metadata` без сети из самого дерева; его сбой — отказ, а не
/// пропуск. Общая часть шага калитки и `cargo dacc rules`.
pub(crate) fn workspace_fresh(tree: &Path, config: &Config) -> Result<Freshness, Fail> {
    if let Some(led) = led_by_pin(tree, WORKSPACE) {
        return Ok(led);
    }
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
pub(crate) const PROJECTIONS: &str = "rules projections";

/// Шаг 6: проекции правил о форме дерева — `dacc.rules` в корне и `dacc.allow` в каждом члене —
/// совпадают со свежим порождением `emit rules`. Нет ни `dacc.rules`, ни записей правил — у шага
/// нет предмета; записи без проекции — устаревшие проекции. Общая часть шага калитки и
/// `cargo dacc rules`.
pub(crate) fn projections_fresh(tree: &Path, config: &Config) -> Result<Freshness, Fail> {
    if let Some(led) = led_by_pin(tree, PROJECTIONS) {
        return Ok(led);
    }
    let has_file = tree.join(rules_emit::RULES_FILE).is_file();
    let has_records = fs::read_dir(tree.join(&config.doc).join("rule"))
        .is_ok_and(|mut records| records.next().is_some());
    if !has_file && !has_records {
        return Ok(Freshness::NoSubject(format!(
            "{PROJECTIONS}: no dacc.rules and no rule records in the tree — step not run"
        )));
    }
    let step = |text: String| format!("{PROJECTIONS}: {text}");
    let fresh =
        rules_emit::render(tree, config).map_err(|problem| refused(PROJECTIONS, problem))?;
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

/// Шаг 4: `AGENTS.md` дерева совпадает с выводом генератора `emit all`; генератор берёт
/// настройку проверяемого дерева. Нет файла — у шага нет предмета. Общая часть шага калитки
/// и `emit all --check`.
pub(crate) fn directives_fresh(tree: &Path, config: &Config) -> Result<Freshness, Fail> {
    if let Some(led) = led_by_pin(tree, DIRECTIVES) {
        return Ok(led);
    }
    let path = tree.join("AGENTS.md");
    if !path.is_file() {
        return Ok(Freshness::NoSubject(
            "directives: no AGENTS.md in the tree — step not run".to_owned(),
        ));
    }
    // Нечитаемый файл сверяется как пустой, как в `emit all --check`.
    let committed = fs::read_to_string(&path).unwrap_or_default();
    if committed != crate::access::directives(config) {
        return Err(Fail {
            step: "directives: AGENTS.md is stale — run cargo dacc emit all".to_owned(),
            refusal: code::DIRECTIVES_STALE,
            exit_code: 1,
        });
    }
    Ok(Freshness::Fresh)
}

/// Имя шага блоков заметок в перечне невыполненных и в тексте отказа.
pub(crate) const CHANGELOG: &str = "changelog";

/// Шаг 7: размеченные блоки Upgrade notes в `CHANGELOG.md` дерева совпадают с порождением
/// `emit changelog` из записей `upgrade!`; выпуск записей без блока и негодные метки — отказ с
/// кодом `changelog-block`. Нет файла или меток — у шага нет предмета. Общая часть шага калитки
/// и `emit all --check`.
pub(crate) fn changelog_fresh(tree: &Path, config: &Config) -> Result<Freshness, Fail> {
    if let Some(led) = led_by_pin(tree, CHANGELOG) {
        return Ok(led);
    }
    let step = |text: String| format!("{CHANGELOG}: {text}");
    let notes =
        changelog_emit::fresh(tree, config).map_err(|problem| refused(CHANGELOG, problem))?;
    let Some(notes) = notes else {
        return Ok(Freshness::NoSubject(step(format!(
            "no marked upgrade-notes block in {} — step not run",
            changelog_emit::FILE
        ))));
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
    Ok(Freshness::Fresh)
}

impl Gate {
    /// Шаг 4: см. [`directives_fresh`].
    pub(super) fn directives(&mut self) -> Result<(), Fail> {
        let outcome = directives_fresh(&self.tree, &self.config)?;
        self.settle(DIRECTIVES, outcome);
        Ok(())
    }

    /// Шаг 5: см. [`workspace_fresh`].
    pub(super) fn workspace(&mut self) -> Result<(), Fail> {
        let outcome = workspace_fresh(&self.tree, &self.config)?;
        self.settle(WORKSPACE, outcome);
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

    /// Шаг 7: см. [`changelog_fresh`].
    pub(super) fn changelog(&mut self) -> Result<(), Fail> {
        let outcome = changelog_fresh(&self.tree, &self.config)?;
        self.settle(CHANGELOG, outcome);
        Ok(())
    }
}
