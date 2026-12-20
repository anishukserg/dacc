//! Необязательные каталоги записей реестра: вид, чей каталог может отсутствовать, и его скан.

use std::path::Path;

use super::{scan_plan, PlanKind};
use crate::{workspace, ScanError, ScannedSlug};

/// Реестр сторонних прямых зависимостей: пакет и объяснение, что он даёт
/// (ADR-2026-082).
pub const THIRD_PARTIES: PlanKind = PlanKind {
    macro_name: "third_party",
    module: "third_party",
    reference: "ThirdPartyRef",
    record: "ThirdParty",
    crate_name: "dacc_work",
    item: "THIRD_PARTY",
    all: "ALL_THIRD_PARTIES",
    noun: "Third-party dependency",
    lower: "third-party dependency",
    plural: "third-party dependencies",
};

impl PlanKind {
    /// Каталог записей вида в каталоге реестра: имя модуля вида.
    pub(crate) const fn dir(&self) -> &'static str {
        self.module
    }
}

/// Сканирует необязательный каталог вида в каталоге реестра `registry_dir`: нет каталога — вид
/// пуст, и реестр без таких записей остаётся валидным.
pub(crate) fn scan_optional(
    registry_dir: &Path,
    kind: &PlanKind,
) -> Result<Vec<ScannedSlug>, ScanError> {
    let dir = registry_dir.join(kind.dir());
    if dir.is_dir() {
        scan_plan(&dir, kind)
    } else {
        Ok(Vec::new())
    }
}

/// Скан необязательного каталога вида и, при наличии снимка рабочего пространства, проверка его
/// записей: `name_of` читает у записи то, что она называет (член; пакет и оценку), `check` сверяет
/// названное со снимком (`check(члены, названное по записям, файл снимка)`). Нет снимка — сверять
/// не с чем.
pub(crate) fn scan_checked<T>(
    registry_dir: &Path,
    kind: &PlanKind,
    name_of: impl Fn(&ScannedSlug) -> Result<T, ScanError>,
    check: impl Fn(&[workspace::Member], &[(&ScannedSlug, T)], &str) -> Result<(), ScanError>,
) -> Result<Vec<ScannedSlug>, ScanError> {
    let records = scan_optional(registry_dir, kind)?;
    if let Some((file, members)) = workspace::read(registry_dir)? {
        let named = records
            .iter()
            .map(|record| Ok((record, name_of(record)?)))
            .collect::<Result<Vec<_>, ScanError>>()?;
        check(&members, &named, &file)?;
    }
    Ok(records)
}
