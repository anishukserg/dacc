//! Крейт-фикстура во временном каталоге для проверок `check_crate`; общая у файлов `tests/`.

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

    // Файлу охвата хватает `check_member` напрямую.
    #[allow(dead_code)]
    pub fn check(&self, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
        self.check_root("src/lib.rs", rules, allow)
    }

    /// Проверка с корневым файлом `root` от каталога крейта: `src/main.rs`, `lib.rs`.
    // Корень, отличный от `src/lib.rs`, нужен не каждому файлу тестов.
    #[allow(dead_code)]
    pub fn check_root(&self, root: &str, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
        check_crate(&self.0, Path::new(root), rules, allow)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
