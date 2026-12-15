//! Строгий храповик известного долга (решение 40, правило `r-file-size`): рост меры и
//! молчаливое уменьшение — одинаково ошибки, а погашенная запись убирается явно. Код
//! вердикта один с макросом `check_crate!()` и шагом калитки `rules`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use dacc_rules::{check_crate, AllowEntry, MeasureBuf, Rule};
use std::fs;
use std::path::{Path, PathBuf};

/// Предел файла в строках у правила фикстуры.
const LIMIT: usize = 10;

/// Замороженная мера файла-долга.
const FROZEN: usize = 15;

/// Крейт-фикстура с одним файлом из `lines` строк; каталог удаляется вместе с ней.
struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str, lines: usize) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("dacc-rules-ratchet")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).expect("каталог фикстуры создан");
        fs::write(dir.join("src/lib.rs"), "").expect("корень записан");
        fs::write(dir.join("src/debt.rs"), "//\n".repeat(lines)).expect("файл долга записан");
        Fixture(dir)
    }

    /// Вердикт с записью долга на файл `src/debt.rs` в `recorded` строк, если она есть.
    fn errors(&self, recorded: Option<usize>) -> Vec<String> {
        let rules = [Rule::new(
            "r-file-size",
            MeasureBuf::FileLines {
                limit: LIMIT,
                test_limit: LIMIT,
            },
        )];
        let allow: Vec<AllowEntry> = recorded
            .map(|measure| AllowEntry {
                rule: "r-file-size".to_owned(),
                path: "src/debt.rs".to_owned(),
                measure,
                discharge: "w-split-debt".to_owned(),
            })
            .into_iter()
            .collect();
        check_crate(&self.0, Path::new("src/lib.rs"), &rules, &allow).errors
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Люфт заморозки закрыт: заморозка держится, а рост меры сверх неё и уменьшение без
/// обновления записи — обе ошибки, с именем файла и обеими мерами в тексте.
#[dacc_derive::doc_anchor(id = "baseline-slack-is-a-violation")]
#[test]
fn baseline_slack_is_a_violation() {
    let held = Fixture::new("held", FROZEN);
    assert!(
        held.errors(Some(FROZEN)).is_empty(),
        "заморозка держится: {:?}",
        held.errors(Some(FROZEN))
    );

    let grown = Fixture::new("grown", FROZEN + 1);
    let errors = grown.errors(Some(FROZEN));
    assert_eq!(errors.len(), 1, "рост сверх записи — отказ: {errors:?}");
    assert!(
        errors[0].starts_with("src/debt.rs: r-file-size: ")
            && errors[0].contains(&format!(
                "measure {} is above the recorded {FROZEN}",
                FROZEN + 1
            )),
        "{errors:?}"
    );

    let shrunk = Fixture::new("shrunk", FROZEN - 1);
    let errors = shrunk.errors(Some(FROZEN));
    assert_eq!(errors.len(), 1, "уменьшение без записи — отказ: {errors:?}");
    assert!(
        errors[0].contains(&format!(
            "measure {} is below the recorded {FROZEN}",
            FROZEN - 1
        )),
        "{errors:?}"
    );
}

/// Нарушение без записи и погашенная запись — ошибки решений: долг вносится и убирается явно.
#[test]
fn new_violations_and_paid_entries_are_refused() {
    let fresh = Fixture::new("fresh", FROZEN);
    let errors = fresh.errors(None);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("record known debt"), "{errors:?}");

    let paid = Fixture::new("paid", LIMIT);
    let errors = paid.errors(Some(FROZEN));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("remove the entry"), "{errors:?}");
}
