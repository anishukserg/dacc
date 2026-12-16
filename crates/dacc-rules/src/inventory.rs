//! Проверка меры `PatternInventory`: вхождения шаблона лексем сверяются с закреплённым списком
//! (решение 68).
//!
//! **Что мера нового.** Вхождения ищет тот же судья, что у `ForbiddenPattern` (`forbidden.rs`):
//! шаблон, область и `production_only` общие, мера файла — число вхождений. Новое — смысл
//! записи `dacc.allow`. У `ForbiddenPattern` запись — известный долг: у неё есть исполнитель, она
//! считается в `debt_capacity`, и храповик заставляет её снижать. У `PatternInventory` запись —
//! закрепление: допустимое число вхождений файла, принятое навсегда, без исполнителя и вне
//! `debt_capacity`. Запись и там и тут — строка `dacc.allow` по паре «правило — путь»; что она
//! значит, говорит мера правила. Закрепления лежат в поле `inventory` записи `rule!`, а не в
//! `known`: `known` — долг, а закреплённый `unsafe` долгом не является.
//!
//! **Два режима.** `exact` — число вхождений файла равно закреплённому, и расхождение в любую
//! сторону ошибка: новое вхождение (в том числе в файле без закрепления — там закреплено ноль),
//! убранное вхождение, закреплённый файл, которого нет среди сканируемых. Равенство по файлам
//! даёт и двусторонний храповик известного долга, поэтому `exact` новой проверки не вводит: новое
//! здесь то, что запись не долг. `ratchet-down` — вхождений не больше закреплённого; меньше —
//! не ошибка, и устаревшей записи в нём нет. Это единственное новое правило сверки.
//!
//! **Как записывается убыль.** Сам `emit` исходников не читает и числа не меняет: убыль
//! записывается правкой поля `inventory` записи и `cargo dacc emit rules`. В режиме `exact` её
//! требует вердикт («lower the inventory entry to N»). В режиме `ratchet-down` она добровольна, и
//! честная цена этого — запас: файл, где вхождений стало меньше, пока запись не снижена, допускает
//! возврат до старого числа. Запись снижают, когда убыль достигнута; снижение — ужесточение и
//! трейлера `Dacc-Loosen` не требует. Рост записи — ручка `dacc.allow`, как у долга.
//!
//! **Что считается вхождением и где.** То, что считает `ForbiddenPattern`: токены вне комментариев
//! и строки только как атомы шаблона (`pattern.rs`), непересекающиеся, слева направо; файлы
//! области, за вычетом тестовых при `production_only`. Закрепление файла вне области или тестового
//! файла при `production_only` — не запись на вхождения: файла среди сканируемых нет, и `exact`
//! называет это отдельным текстом.
//!
//! **Граница честная.** Шаблон лексический (`pattern.rs`): переименование импорта его обходит.
//! Закрепляется число вхождений файла, а не их места: `unsafe`, перенесённый внутри файла, число не
//! меняет, а убранный и добавленный в одном файле взаимно гасятся.

use crate::forbidden::Forbidden;
use crate::judge::lines_phrase;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::project::AllowEntry;
use crate::scan::Parsed;
use std::collections::{BTreeMap, BTreeSet};

/// Режим сверки с закреплённым списком.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Число равно закреплённому.
    Exact,
    /// Число не больше закреплённого.
    RatchetDown,
}

impl Mode {
    /// Разбор режима: ровно `exact` или `ratchet-down`, без регистра и пробелов. Отказ называет
    /// оба допустимых значения.
    pub(crate) fn parse(text: &str) -> Result<Mode, String> {
        match text {
            "exact" => Ok(Mode::Exact),
            "ratchet-down" => Ok(Mode::RatchetDown),
            other => Err(format!(
                "mode `{other}` is neither `exact` nor `ratchet-down` — write one of the two, in lower case"
            )),
        }
    }
}

/// Разобранная мера `PatternInventory`: вхождения ищет судья `ForbiddenPattern`, сверяет режим.
pub(crate) struct Inventory {
    sites: Forbidden,
    mode: Mode,
}

impl Inventory {
    /// `Ok(None)` — мера не `PatternInventory`; ошибка — параметры не разбираются (правило,
    /// собранное руками, а не разбором проекции).
    pub(crate) fn compile(measure: &MeasureBuf) -> Result<Option<Inventory>, String> {
        let MeasureOf::PatternInventory {
            pattern,
            scope,
            production_only,
            mode,
        } = measure
        else {
            return Ok(None);
        };
        measure.validate()?;
        Ok(Some(Inventory {
            sites: Forbidden::new(pattern, scope, *production_only)?,
            mode: Mode::parse(mode)?,
        }))
    }

    /// Строки вхождений в файле `rel` (от каталога крейта); `None` — файл правило не смотрит.
    pub(crate) fn hits(&self, rel: &str, test_path: bool, file: &Parsed<'_>) -> Option<Vec<usize>> {
        self.sites.hits(rel, test_path, file)
    }

    /// Сверка вхождений с закреплениями правила `rule`. `seen` — файлы, которые правило смотрит,
    /// и строки их вхождений; `pins` — записи `dacc.allow` правила; `broken` — файлы, которые не
    /// разобрались (ошибка о них уже есть, второй не нужно). Ошибки дописываются в `errors`.
    pub(crate) fn judge(
        &self,
        rule: &str,
        seen: &[(&str, &[usize])],
        pins: &[&AllowEntry],
        broken: &BTreeSet<&str>,
        errors: &mut Vec<String>,
    ) {
        let mut pinned: BTreeMap<&str, usize> = BTreeMap::new();
        for pin in pins {
            if pinned.insert(pin.path.as_str(), pin.measure).is_some() {
                errors.push(format!(
                    "{}: {rule}: duplicate allow entry — keep one",
                    pin.path
                ));
            }
        }
        let found: BTreeMap<&str, &[usize]> = seen.iter().copied().collect();
        let paths: BTreeSet<&str> = pinned
            .keys()
            .copied()
            .chain(
                found
                    .iter()
                    .filter(|(_, lines)| !lines.is_empty())
                    .map(|(path, _)| *path),
            )
            .collect();
        for path in paths.difference(broken) {
            let expected = pinned.get(path).copied().unwrap_or(0);
            self.judge_path(path, rule, expected, &found, errors);
        }
    }

    /// Сверка одного файла: сколько вхождений закреплено (`expected`) и сколько найдено в `found`.
    fn judge_path(
        &self,
        path: &str,
        rule: &str,
        expected: usize,
        found: &BTreeMap<&str, &[usize]>,
        errors: &mut Vec<String>,
    ) {
        let lines = found.get(path).copied().unwrap_or(&[]);
        let actual = lines.len();
        let head = self.head(path, rule, expected);
        if actual > expected {
            errors.push(format!(
                "{head}, found {actual} at {} — remove the new occurrence or record it in the inventory",
                lines_phrase(lines)
            ));
        } else if actual < expected && self.mode == Mode::Exact {
            let action = if !found.contains_key(path) {
                "the file is not among the files the rule scans; remove the inventory entry"
                    .to_owned()
            } else if actual == 0 {
                "remove the inventory entry".to_owned()
            } else {
                format!("lower the inventory entry to {actual}")
            };
            errors.push(format!("{head}, found {actual} — {action}"));
        }
    }

    /// Начало каждого сообщения: файл, правило, шаблон и закреплённое число словами режима.
    fn head(&self, path: &str, rule: &str, expected: usize) -> String {
        let verb = match self.mode {
            Mode::Exact => "expects",
            Mode::RatchetDown => "allows at most",
        };
        let plural = if expected == 1 { "" } else { "s" };
        format!(
            "{path}: {rule}: pattern `{}`: the inventory {verb} {expected} occurrence{plural}",
            self.sites.pattern_display()
        )
    }
}
