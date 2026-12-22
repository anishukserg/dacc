//! Каталог теста адаптера базы: файлы дерева, из которых адаптер читает тела и имена членов.

use std::fs;
use std::path::PathBuf;

/// Временный каталог теста; снимается вместе со значением.
pub(super) struct TestTree {
    pub(super) dir: PathBuf,
}

impl TestTree {
    /// Пустой каталог теста `name` (имена тестов разные: каталог зависит от имени и процесса).
    pub(super) fn new(name: &str) -> TestTree {
        let dir = std::env::temp_dir().join(format!("dacc-baseline-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("каталог");
        TestTree { dir }
    }

    /// Пишет файл `file` (каталоги пути создаются) с текстом `text`.
    pub(super) fn write(&self, file: &str, text: &str) {
        let path = self.dir.join(file);
        fs::create_dir_all(path.parent().expect("каталог файла")).expect("каталог файла");
        fs::write(path, text).expect("файл");
    }
}

impl Drop for TestTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
