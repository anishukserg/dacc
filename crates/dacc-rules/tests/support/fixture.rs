//! Крейт-фикстура во временном каталоге для проверок `check_crate`; общая у файлов `tests/`.

// Каждый файл тестов пользуется своей частью помощников (`check` — не всем, `check_root` — не всем).
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::unwrap_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use dacc_core::test_helpers::ScenarioDir;
use dacc_rules::{check_crate, AllowEntry, Rule, Verdict};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Крейт-фикстура; каталог под стражем сценариев: удаляется вместе с ней, если тест не упал.
pub(crate) struct Fixture(pub ScenarioDir);

impl Fixture {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        Fixture(dacc_core::target_scenario_dir!(&format!(
            "rules-fixture-{number}"
        )))
    }

    pub(crate) fn file(&self, rel: &str, text: &str) -> &Self {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        self
    }

    pub(crate) fn check(&self, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
        self.check_root("src/lib.rs", rules, allow)
    }

    /// Проверка с корневым файлом `root` от каталога крейта: `src/main.rs`, `lib.rs`.
    pub(crate) fn check_root(&self, root: &str, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
        check_crate(&self.0, Path::new(root), rules, allow)
    }
}
