//! Крейт-фикстура во временном каталоге для проверок `check_crate`; общая у файлов `tests/`.

// Каждый файл тестов пользуется своей частью помощников (`check` — не всем, `check_root` — не всем).
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::unwrap_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 5 мест на 2026-12-15")]

use dacc_rules::{check_crate, AllowEntry, Rule, Verdict};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Крейт-фикстура; каталог удаляется вместе с ней.
pub struct Fixture(pub PathBuf);

impl Fixture {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "dacc-rules-fixture-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        Fixture(dir)
    }

    pub fn file(&self, rel: &str, text: &str) -> &Self {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        self
    }

    pub fn check(&self, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
        self.check_root("src/lib.rs", rules, allow)
    }

    /// Проверка с корневым файлом `root` от каталога крейта: `src/main.rs`, `lib.rs`.
    pub fn check_root(&self, root: &str, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
        check_crate(&self.0, Path::new(root), rules, allow)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
