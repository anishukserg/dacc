//! Обратное к `Verdict::json`: вердикт успеха из машинной строки (работа
//! w-hook-verdict-tests). Хук коммита получает от внешней калитки только JSON и
//! печатает прозу тем же `Verdict::text`, что и прямой `cargo dacc gate`:
//! второго сборщика строки нет. Разбор лежит рядом с `json()` в модуле калитки,
//! чтобы поле, добавленное в одну сторону, не потерялось в другой, а круг
//! `json` → `from_json` → `text` держит тест хука.

use super::{TestsProfile, Verdict};
use crate::json_read::{self, Value};

impl Verdict {
    /// Вердикт успеха из строки `Verdict::json`. `None` для отказа, для не-JSON и
    /// для строки без `passed` и `total`. Поле `tests_profile` без обоих счётов
    /// строку портит, а не додумывается нулями.
    pub(crate) fn from_json(json: &str) -> Option<Verdict> {
        let value = json_read::parse(json).ok()?;
        if !matches!(value.get("ok"), Some(Value::Bool(true))) {
            return None;
        }
        let number = |key: &str| match value.get(key)? {
            Value::Number(text) => text.parse::<usize>().ok(),
            _ => None,
        };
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
        })
    }
}
