//! Обратное к `Verdict::json`: вердикт успеха из машинной строки (работа
//! w-hook-verdict-tests). Хук коммита получает от внешней калитки только JSON и
//! печатает прозу тем же `Verdict::text`, что и прямой `cargo dacc gate`:
//! второго сборщика строки нет. Разбор лежит рядом с `json()` в модуле калитки,
//! чтобы поле, добавленное в одну сторону, не потерялось в другой, а круг
//! `json` → `from_json` → `text` держит тест хука.

use super::{TestsCount, TestsProfile, Verdict};
use crate::json_read::{self, Value};

/// Счёт `(passed, total)` из строки `Verdict::json`, когда прочие части её не
/// читаются: калитка и хук дерева с инструментом бывают разных версий, и хук
/// печатает хотя бы счёт, а не голое `GATE OK`. Непрочитанное нулями не додумывается.
pub(crate) fn counts_from_json(json: &str) -> Option<(usize, usize)> {
    let value = json_read::parse(json).ok()?;
    let number = |key: &str| value.get(key)?.as_usize();
    Some((number("passed")?, number("total")?))
}

impl Verdict {
    /// Вердикт успеха из строки `Verdict::json`. `None` для отказа, для не-JSON и
    /// для строки без `passed` и `total`. Часть, которую не прочесть (`tests_profile` без
    /// счёта, нечисловые `tests_passed` и `tests_floor`, `tier` без `packages` или `steps`), портит весь разбор, а не
    /// додумывается нулями; счёт тогда даёт [`counts_from_json`].
    pub(crate) fn from_json(json: &str) -> Option<Verdict> {
        let value = json_read::parse(json).ok()?;
        if !matches!(value.get("ok"), Some(Value::Bool(true))) {
            return None;
        }
        let number = |key: &str| value.get(key)?.as_usize();
        let names = |key: &str| -> Option<Vec<String>> {
            value
                .get(key)?
                .as_array()?
                .iter()
                .map(|item| item.as_str().map(str::to_owned))
                .collect()
        };
        let tests_profile = match value.get("tests_profile") {
            None => None,
            Some(name) => Some(TestsProfile {
                name: name.as_str()?.to_owned(),
                skipped_tests: number("tests_skipped")?,
                skipped_binaries: number("binaries_skipped")?,
            }),
        };
        // Поле числа или пола есть, но не число, — разбор портится, как у профиля.
        let optional = |key: &str| -> Option<Option<usize>> {
            match value.get(key) {
                None => Some(None),
                Some(found) => Some(Some(found.as_usize()?)),
            }
        };
        let (passed, floor) = (optional("tests_passed")?, optional("tests_floor")?);
        let tests_count =
            (passed.is_some() || floor.is_some()).then_some(TestsCount { passed, floor });
        let (nightly, records_tier) = match value.get("tier").and_then(Value::as_str) {
            Some("nightly") => (Some(names("steps")?), None),
            Some("records") => (None, Some(names("packages")?)),
            _ => (None, None),
        };
        Some(Verdict {
            passed: number("passed")?,
            total: number("total")?,
            skipped: names("skipped").unwrap_or_default(),
            attacks: number("attacks"),
            msrv: value.get("msrv").and_then(Value::as_str).map(str::to_owned),
            msrv_attacks: number("msrv_attacks"),
            journal_only: matches!(value.get("journal_only"), Some(Value::Bool(true))),
            records_tier,
            extra: number("extra_passed").zip(number("extra_total")),
            nightly,
            tests_profile,
            tests_count,
        })
    }
}
