//! Записи инструкций повышения версии из реестра upgrade! (решение 44): чтение,
//! действие записи (решение 76) и выбор по диапазону выпусков. Показывает их
//! `cargo dacc upgrade --registry` (`access::upgrade`) и `cargo dacc ls upgrade`; записи DACC,
//! поставляемые с инструментом, читает `upgrade_steps` тем же разбором.

use crate::code;
use crate::record::{field_value, record_fields, string_literal, variant_name};
use crate::work::{usage, Refusal};
use std::fs;
use std::path::Path;

/// Требует ли запись действия от проекта: значение поля `action` записи
/// (`dacc_work::UpgradeAction`), прочитанное из текста.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Проект обязан что-то сделать.
    Required,
    /// Проекту делать нечего.
    None,
    /// Запись старой формы, действие не названо; про неё нельзя сказать, что
    /// делать нечего, поэтому её показывают как обязательную.
    Unmarked,
}

impl Action {
    /// Действие по значению поля `action`: имя варианта в конце пути. Нет поля —
    /// запись старой формы — и нечитаемое значение дают `Unmarked`: запись с
    /// неизвестным значением реестр не собрал бы, а читателю нельзя сказать, что
    /// делать нечего.
    pub(crate) fn of(value: Option<&str>) -> Action {
        match value.map(variant_name).as_deref() {
            Some("Required") => Action::Required,
            Some("None") => Action::None,
            _ => Action::Unmarked,
        }
    }

    /// Имя варианта, как оно записано в реестре.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Action::Required => "Required",
            Action::None => "None",
            Action::Unmarked => "Unmarked",
        }
    }

    /// Запись надо прочесть с текстом how: всё, кроме `None`.
    pub(crate) fn is_required(self) -> bool {
        self != Action::None
    }
}

/// Шаг записи лежит в диапазоне выпусков (from, to]. Без `from` берётся
/// точное совпадение с `to`, без `to` — весь реестр.
pub(crate) fn in_range(record: &UpgradeRecord, from: Option<&str>, to: Option<&str>) -> bool {
    let step = version_key(&record.to);
    match (from, to) {
        (Some(from), Some(to)) => step > version_key(from) && step <= version_key(to),
        (Some(from), None) => step > version_key(from),
        (None, Some(to)) => record.to == to,
        (None, None) => true,
    }
}

/// Числовой ключ версии: `0.10.0` позже `0.7.0`. Нечисловой остаток
/// компоненты (`1-rc1`) отбрасывается.
pub(crate) fn version_key(version: &str) -> Vec<u64> {
    version
        .split('.')
        .map(|part| {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().unwrap_or(0)
        })
        .collect()
}

/// Запись инструкции повышения версии, прочитанная из текста файла `u-*.rs`.
pub(crate) struct UpgradeRecord {
    pub(crate) to: String,
    pub(crate) subject: String,
    pub(crate) how: String,
    pub(crate) action: Action,
    /// Имя файла записи: порядок записей внутри выпуска и идентификатор.
    file: String,
}

impl UpgradeRecord {
    pub(crate) fn parse(text: &str, file: &str) -> Option<UpgradeRecord> {
        let fields = record_fields(text);
        let string = |key: &str| field_value(&fields, key).and_then(string_literal);
        Some(UpgradeRecord {
            to: string("to")?,
            subject: string("subject")?,
            how: string("how")?,
            action: Action::of(field_value(&fields, "action")),
            file: file.to_owned(),
        })
    }

    /// Идентификатор записи: имя файла без расширения.
    pub(crate) fn id(&self) -> &str {
        self.file.strip_suffix(".rs").unwrap_or(&self.file)
    }
}

/// Читает записи upgrade! из каталога; отсутствующий каталог — пустой реестр.
/// Порядок детерминирован: по версии выпуска, внутри выпуска — по имени файла.
pub(crate) fn read_upgrades(dir: &Path) -> Result<Vec<UpgradeRecord>, Refusal> {
    let mut records = Vec::new();
    if !dir.is_dir() {
        return Ok(records);
    }
    let entries = fs::read_dir(dir).map_err(|error| {
        usage(
            code::PLAN_NOT_READ,
            format!("upgrade {} not read: {error}", dir.display()),
        )
    })?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if Path::new(&name).extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let text = fs::read_to_string(entry.path()).unwrap_or_default();
        if let Some(record) = UpgradeRecord::parse(&text, &name) {
            records.push(record);
        }
    }
    Ok(ordered(records))
}

/// Записи в порядке ответа: по версии выпуска, внутри выпуска — по имени файла. Тот же порядок
/// у записей реестра дерева и у поставляемых с инструментом (`upgrade_steps`).
pub(crate) fn ordered(mut records: Vec<UpgradeRecord>) -> Vec<UpgradeRecord> {
    // Порядок записей — по имени файла; сортировка по версии устойчива.
    records.sort_by(|a, b| a.file.cmp(&b.file));
    records.sort_by_key(|record| version_key(&record.to));
    records
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Запись upgrade! читает to/subject/how из текста файла; без секции после
    /// `;` её действие — `Unmarked`.
    #[test]
    fn upgrade_record_parses_fields() {
        let record = UpgradeRecord::parse(
            "dacc_work::upgrade!(\"u-x\",\n    from: NonEmptyStr::new(\"0.3.0\"),\n    to: NonEmptyStr::new(\"0.4.0\"),\n    subject: NonEmptyStr::new(\"s\"),\n    how: NonEmptyStr::new(\"h\"),\n);",
            "u-x.rs",
        )
        .unwrap();
        assert_eq!(record.to, "0.4.0");
        assert_eq!(record.subject, "s");
        assert_eq!(record.how, "h");
        assert_eq!(record.action, Action::Unmarked);
        assert_eq!(record.id(), "u-x");
    }

    fn action_of(section: &str) -> Action {
        let text = format!(
            "dacc_work::upgrade!(\"u-x\",\n    from: NonEmptyStr::new(\"1.0.0\"),\n    to: NonEmptyStr::new(\"1.1.0\"),\n    subject: NonEmptyStr::new(\"s\"),\n    how: NonEmptyStr::new(\"h\"){section}\n);"
        );
        UpgradeRecord::parse(&text, "u-x.rs").unwrap().action
    }

    /// Секция после `;` читается как обычные поля записи: действие берётся по
    /// имени варианта, как бы ни был записан путь, а комментарий и строка с тем же
    /// словом его не подменяют.
    #[test]
    fn the_action_is_read_from_the_section_after_the_semicolon() {
        assert_eq!(action_of("; action: UpgradeAction::None"), Action::None);
        assert_eq!(
            action_of(";\n    action: dacc_work::UpgradeAction::Required,"),
            Action::Required
        );
        assert_eq!(
            action_of("; action: dacc::UpgradeAction::Unmarked"),
            Action::Unmarked
        );
        assert_eq!(action_of(""), Action::Unmarked);
        assert_eq!(action_of(";"), Action::Unmarked);
        assert_eq!(
            action_of("; // action: UpgradeAction::None\n"),
            Action::Unmarked
        );
        // Неизвестное значение: запись не собралась бы, читатель не скажет «нечего».
        assert_eq!(
            action_of("; action: UpgradeAction::Maybe"),
            Action::Unmarked
        );
    }

    /// Запись без `None` надо читать с how; `None` — единственное «делать нечего».
    #[test]
    fn only_none_means_nothing_to_do() {
        assert!(Action::Required.is_required());
        assert!(Action::Unmarked.is_required());
        assert!(!Action::None.is_required());
        assert_eq!(Action::of(None), Action::Unmarked);
    }
}
