//! Команда `upgrade`: шаги повышения версии из реестра upgrade! (решение 44).

use crate::code;
use crate::record::field_string;
use crate::work::{finish, usage, words, Context, Refusal};
use std::ffi::OsString;
use std::fs;
use std::path::Path;

/// `cargo dacc upgrade [<from>] <to>` (решение 44): шаги повышения версии из
/// реестра upgrade!, сгруппированные по версии. Без аргументов — все шаги.
pub fn run_upgrade(args: &[OsString]) -> u8 {
    finish(words(args).and_then(|(words, _)| {
        let (from, to) = match words.as_slice() {
            [] => (None, None),
            [to] => (None, Some(to.as_str())),
            [from, to] => (Some(from.as_str()), Some(to.as_str())),
            _ => return Err(usage(code::USAGE, "upgrade [<from>] <to>")),
        };
        upgrade(from, to)
    }))
}

/// Читает реестр upgrade! и печатает шаги subject + how по версиям.
fn upgrade(from: Option<&str>, to: Option<&str>) -> Result<u8, Refusal> {
    let context = Context::open()?;
    let dir = context.repo.root.join(context.repo.config.upgrade_dir());
    let records = read_upgrades(&dir)?;
    let selected: Vec<&UpgradeRecord> = records
        .iter()
        .filter(|record| in_range(record, from, to))
        .collect();
    if selected.is_empty() {
        let target = to.map_or("the registry".to_owned(), str::to_string);
        println!("no upgrade steps for {target}");
        return Ok(0);
    }
    let mut current = None;
    for step in selected {
        if current != Some(step.to.as_str()) {
            println!("Upgrade to {}:", step.to);
            current = Some(step.to.as_str());
        }
        println!("  {}: {}", step.subject, step.how);
    }
    Ok(0)
}

/// Шаг записи лежит в диапазоне выпусков (from, to]. Без `from` берётся
/// точное совпадение с `to`, без `to` — весь реестр.
fn in_range(record: &UpgradeRecord, from: Option<&str>, to: Option<&str>) -> bool {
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
    /// Имя файла записи: порядок записей внутри выпуска.
    file: String,
}

impl UpgradeRecord {
    pub(crate) fn parse(text: &str, file: &str) -> Option<UpgradeRecord> {
        Some(UpgradeRecord {
            to: field_string(text, "to")?,
            subject: field_string(text, "subject")?,
            how: field_string(text, "how")?,
            file: file.to_owned(),
        })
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
        if !name.ends_with(".rs") {
            continue;
        }
        let text = fs::read_to_string(entry.path()).unwrap_or_default();
        if let Some(record) = UpgradeRecord::parse(&text, &name) {
            records.push(record);
        }
    }
    // Порядок записей — по имени файла; сортировка по версии устойчива.
    records.sort_by(|a, b| a.file.cmp(&b.file));
    records.sort_by_key(|record| version_key(&record.to));
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Запись upgrade! читает from/to/subject/how из текста файла.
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
    }
}
