//! Скан записей `third_party!` и проверка полноты сторонних прямых зависимостей
//! (ADR-2026-082, работа w-component-direct-deps): у каждой сторонней прямой
//! зависимости любого члена и любого вида снимка `workspace.tsv` ровно одна
//! запись с её `package`, а запись без такой зависимости — лишняя.
//!
//! Судит скан, как полноту компонентов ([`crate::component`]): компилятор видит
//! только то, что записано. Свежесть снимка проверяет шаг калитки `workspace`,
//! поэтому отдельного шага у этой проверки нет. Нет снимка — сверять не с чем.
//!
//! Проверка — по запросу проекта: её включает хотя бы одна запись `third_party!`. Каталог её не
//! включает: пустой каталог git не хранит, и дерево с ним судилось бы иначе, чем клон. Реестр 1.1
//! без записей собирается как прежде, и снимок без поля `ext=` ему не мешает (обещание GUARANTEES:
//! запись формы 1.1 собирается на каждом выпуске 1.x без правок). Нет снимка — сверять не с чем,
//! и записи тогда не проверяются.

use std::{collections::BTreeMap, fs};

use crate::{record_text, workspace, ScanError, ScannedSlug};

/// Пакет записи — строковое значение поля `package:`; поля читает общий разбор записей.
pub(crate) fn package_of(record: &ScannedSlug) -> Result<String, ScanError> {
    let text =
        fs::read_to_string(&record.file).map_err(|error| ScanError::Io(error.to_string()))?;
    let fields = record_text::record_fields(&text);
    record_text::field_value(&fields, "package")
        .and_then(record_text::string_literal)
        .ok_or_else(|| {
            ScanError::parse(
                &record.file,
                "third_party! has no `package:` field with the package name",
            )
        })
}

/// Сторонние прямые зависимости по пакетам: имя пакета → первый член, который от него зависит.
fn dependents(members: &[workspace::Member]) -> BTreeMap<&str, &str> {
    let mut out = BTreeMap::new();
    for member in members {
        for dep in member.ext.iter().flatten() {
            out.entry(dep.name.as_str()).or_insert(member.name.as_str());
        }
    }
    out
}

/// Проверка включается хотя бы одной записью в `records` (по запросу проекта; без записей её нет).
/// Тогда в снимке у каждого члена должно быть поле `ext=`, иначе снимок устарел; каждая сторонняя
/// прямая зависимость покрыта ровно одной записью, лишних записей нет.
pub(crate) fn check_completeness(
    members: &[workspace::Member],
    records: &[(&ScannedSlug, String)],
    snapshot: &str,
) -> Result<(), ScanError> {
    if records.is_empty() {
        return Ok(());
    }
    if let Some(member) = members.iter().find(|member| member.ext.is_none()) {
        return Err(ScanError::StaleSnapshot {
            file: snapshot.to_owned(),
            detail: format!(
                "the member {} has no `ext=` field and the registry has third_party records, the snapshot is of the old format",
                member.name
            ),
        });
    }
    let wanted = dependents(members);
    let slugs_of = |package: &str| -> Vec<&str> {
        records
            .iter()
            .filter(|(_, named)| named == package)
            .map(|(record, _)| record.slug.as_str())
            .collect()
    };
    let refuse = |detail: String| ScanError::ThirdParty {
        file: snapshot.to_owned(),
        detail,
    };
    for (package, member) in &wanted {
        match slugs_of(package).as_slice() {
            [_] => {}
            [] => {
                return Err(refuse(format!(
                    "package {package} (a direct dependency of {member}) has no third_party! record"
                )));
            }
            many => {
                return Err(refuse(format!(
                    "package {package} has more than one third_party! record ({})",
                    many.join(", ")
                )));
            }
        }
    }
    for (record, package) in records {
        if !wanted.contains_key(package.as_str()) {
            let slug = &record.slug;
            return Err(refuse(format!(
                "{slug} names package {package}, which no workspace member depends on directly"
            )));
        }
    }
    Ok(())
}
