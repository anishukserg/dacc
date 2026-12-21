//! Общие суждения `pattern_gap` и `pattern_literal`: опись шаблона держит число вхождений в файле
//! и атрибут `RequiredAttr` не берёт ни разрыва, ни атома. Файлы называют только свои данные.

use crate::fixture::Fixture;
use dacc_rules::{AllowEntry, MeasureBuf, Rule};

fn pin(rule: &str, path: &str, count: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure: count,
        discharge: "w-pin".to_owned(),
    }
}

/// Опись `rule` (`r-pinned`) на файле `src/a.rs` с текстом `calls` держит ровно три вхождения: с
/// записью на три проходит, с записью на два и без записи — ровно одна ошибка.
pub(crate) fn inventory_pins_three_occurrences(calls: &str, rule: &Rule) {
    let f = Fixture::new();
    f.file("src/lib.rs", "//! Calls.\n").file("src/a.rs", calls);
    let exact = f.check(
        std::slice::from_ref(rule),
        &[pin("r-pinned", "src/a.rs", 3)],
    );
    assert!(exact.is_ok(), "{:?}", exact.errors);
    let off = f.check(
        std::slice::from_ref(rule),
        &[pin("r-pinned", "src/a.rs", 2)],
    );
    assert_eq!(off.errors.len(), 1, "{:?}", off.errors);
    let unpinned = f.check(std::slice::from_ref(rule), &[]);
    assert_eq!(unpinned.errors.len(), 1, "{:?}", unpinned.errors);
}

/// Атрибут `RequiredAttr`, в котором записан разрыв или атом, — отказ с одним текстом.
pub(crate) fn required_attributes_are_refused(attrs: &[&str]) {
    for attr in attrs {
        let rule = Rule::new(
            "r-attr",
            MeasureBuf::RequiredAttr {
                attr: (*attr).to_owned(),
            },
        );
        let err = rule.validate().err().unwrap_or_default();
        assert!(
            err.contains("attribute holds a literal — a literal has no content in the token stream and cannot be matched"),
            "{attr}: {err}"
        );
    }
}
