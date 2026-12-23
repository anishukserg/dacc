//! Каталог теста адаптера базы: файлы дерева, из которых адаптер читает тела и имена членов.

use dacc_core::test_helpers::ScenarioDir;
use std::fs;

/// Каталог теста под стражем сценариев: снимается вместе со значением, если тест не упал.
pub(super) struct TestTree {
    pub(super) dir: ScenarioDir,
}

impl TestTree {
    /// Пустой каталог теста `name` (имена тестов разные: каталог зависит от имени и процесса).
    pub(super) fn new(name: &str) -> TestTree {
        TestTree {
            dir: ScenarioDir::in_temp(&format!("baseline-{name}")),
        }
    }

    /// Пишет файл `file` (каталоги пути создаются) с текстом `text`.
    pub(super) fn write(&self, file: &str, text: &str) {
        let path = self.dir.join(file);
        fs::create_dir_all(path.parent().expect("каталог файла")).expect("каталог файла");
        fs::write(path, text).expect("файл");
    }
}
