//! Скан записей `third_party!` и проверка полноты сторонних прямых зависимостей
//! (ADR-2026-082, работа w-component-direct-deps): у каждой сторонней прямой
//! зависимости любого члена и любого вида снимка `workspace.tsv` ровно одна
//! запись с её `package`, а запись без такой зависимости — лишняя.
//!
//! Судит скан, как полноту компонентов ([`crate::component`]): компилятор видит
//! только то, что записано. Свежесть снимка проверяет шаг калитки `workspace`,
//! поэтому отдельного шага у этой проверки нет. Нет снимка — сверять не с чем.
//!
//! Колонка «в продукте» (работа w-component-columns, ADR-2026-082) вычисляется здесь же, по
//! снимку, и сверяется с записью: продукт — публикуемые члены (потребитель линкует их
//! библиотеки), `Yes` — пакет в `ext=` публикуемого члена с видом normal, `Indirect` — только
//! вид build у публикуемого, `No` — иначе (только dev или только непубликуемые члены). Колонки
//! безопасности скан не судит: у них нет источника правды, кроме суждения владельца.
//!
//! Проверка — по запросу проекта: её включает хотя бы одна запись `third_party!`. Каталог её не
//! включает: пустой каталог git не хранит, и дерево с ним судилось бы иначе, чем клон. Реестр 1.1
//! без записей собирается как прежде, и снимок без поля `ext=` ему не мешает (обещание GUARANTEES:
//! запись формы 1.1 собирается на каждом выпуске 1.x без правок). Нет снимка — сверять не с чем,
//! и записи тогда не проверяются.

use std::{collections::BTreeMap, fs};

use crate::{record_text, workspace, ScanError, ScannedSlug};

/// Что запись называет и скан сверяет со снимком: пакет и оценка `in_product` (имя варианта).
pub(crate) struct Named {
    package: String,
    in_product: String,
}

/// Пакет записи — строковое значение поля `package:`, «в продукте» — вариант `Rating::…` поля
/// `in_product:`; поля читает общий разбор записей.
pub(crate) fn named_by(record: &ScannedSlug) -> Result<Named, ScanError> {
    let text =
        fs::read_to_string(&record.file).map_err(|error| ScanError::Io(error.to_string()))?;
    let fields = record_text::record_fields(&text);
    let package =
        record_text::field_value(&fields, "package").and_then(record_text::string_literal);
    let in_product = record_text::field_value(&fields, "in_product")
        .and_then(|value| record_text::unit_variant(value, "Rating"));
    let detail = match (package, in_product) {
        (Some(package), Some(in_product)) => {
            return Ok(Named {
                package,
                in_product: in_product.to_owned(),
            });
        }
        (None, _) => "third_party! has no `package:` field with the package name",
        (_, None) => {
            "third_party! has no `in_product:` field written as a plain `Rating::<variant>`"
        }
    };
    Err(ScanError::parse(&record.file, detail))
}

/// Что дал снимок для «в продукте»: вариант `Rating` и зависимость, которая его определила.
struct Presence<'a> {
    variant: &'static str,
    member: &'a str,
    kind: &'static str,
    published: bool,
}

/// «В продукте» пакета по снимку — единственное место, где оно вычисляется. Берётся сильнейшая
/// зависимость среди членов: normal у публикуемого — `Yes`, build у публикуемого — `Indirect`,
/// остальное — `No`; при равной силе первая по порядку снимка. У пакета без зависимости — `None`.
fn presence<'a>(members: &'a [workspace::Member], package: &str) -> Option<Presence<'a>> {
    members
        .iter()
        .flat_map(|member| {
            member
                .ext
                .iter()
                .flatten()
                .filter(|dep| dep.name == package)
                .map(move |dep| {
                    let published = member.publish == Some(true);
                    let (strength, variant) = match (published, dep.kind) {
                        (true, workspace::Kind::Normal) => (2, "Yes"),
                        (true, workspace::Kind::Build) => (1, "Indirect"),
                        _ => (0, "No"),
                    };
                    (
                        strength,
                        Presence {
                            variant,
                            member: member.name.as_str(),
                            kind: dep.kind.shown(),
                            published,
                        },
                    )
                })
        })
        .reduce(|best, next| if next.0 > best.0 { next } else { best })
        .map(|(_, presence)| presence)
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
/// Тогда в снимке у каждого члена должны быть поля `ext=` и `publish=`, иначе снимок устарел;
/// каждая сторонняя прямая зависимость покрыта ровно одной записью, лишних записей нет, а
/// записанное `in_product` совпадает с вычисленным по снимку ([`presence`]).
pub(crate) fn check_completeness(
    members: &[workspace::Member],
    records: &[(&ScannedSlug, Named)],
    snapshot: &str,
) -> Result<(), ScanError> {
    if records.is_empty() {
        return Ok(());
    }
    if let Some(member) = members
        .iter()
        .find(|member| member.ext.is_none() || member.publish.is_none())
    {
        return Err(ScanError::StaleSnapshot {
            file: snapshot.to_owned(),
            detail: format!(
                "the member {} has no `ext=` and `publish=` fields and the registry has third_party records, the snapshot is of the old format",
                member.name
            ),
        });
    }
    let wanted = dependents(members);
    let slugs_of = |package: &str| -> Vec<&str> {
        records
            .iter()
            .filter(|(_, named)| named.package == package)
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
    for (record, named) in records {
        let (slug, package) = (&record.slug, &named.package);
        let Some(found) = presence(members, package) else {
            return Err(refuse(format!(
                "{slug} names package {package}, which no workspace member depends on directly"
            )));
        };
        if named.in_product != found.variant {
            return Err(refuse(format!(
                "{slug} says `in_product: Rating::{}`, but the snapshot gives Rating::{}: {} depends on {package} as {}, {}",
                named.in_product,
                found.variant,
                found.member,
                found.kind,
                if found.published { "published" } else { "not published" },
            )));
        }
    }
    Ok(())
}
