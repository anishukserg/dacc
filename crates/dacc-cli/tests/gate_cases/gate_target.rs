//! Изоляция каталогов сборки калитки (работа w-gate-target-isolation): каждое
//! выгруженное дерево собирается в своём каталоге, поэтому вердикт всегда
//! получен из бинарей, собранных из проверяемого дерева. Раньше выгрузка
//! коммита хука и выгрузка приземления собирались в один `target/gate` с одним
//! хэшем единицы, а свежесть решали времена изменения файлов двух разных
//! деревьев: cargo объявлял единицу `Fresh`, и тесты шли по старому бинарю.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;
use crate::work_support::two_defects_repo;

use common::TempRepo;
use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

const LIB: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    2\n}\n";

/// Тест, который проходит на значении два.
const TEST_OLD: &str = "#[test]\nfn value_is_two() {\n    assert_eq!(probe::value(), 2);\n}\n";

/// Тот же тест нового дерева ждёт три: на честной сборке он падает.
const TEST_NEW: &str = "#[test]\nfn value_is_two() {\n    assert_eq!(probe::value(), 3);\n}\n";

/// Копия отслеживаемых файлов репозитория в `to`, где у каждого файла время
/// изменения старше любой сборки: так cargo не видит правок, и свежесть
/// единицы целиком зависит от того, чей каталог сборки он читает. Это
/// детерминированный образ гонки, наблюдавшейся при выгрузке хука.
fn copy_with_old_mtimes(repo: &TempRepo, to: &Path) {
    let old = UNIX_EPOCH + Duration::from_hours(24);
    for file in repo.git(&["ls-files"]).lines() {
        let target = to.join(file);
        fs::create_dir_all(target.parent().expect("у файла есть каталог")).expect("каталог копии");
        fs::copy(repo.path(file), &target).expect("файл не скопирован");
        File::options()
            .write(true)
            .open(&target)
            .and_then(|handle| handle.set_modified(old))
            .expect("время изменения не выставлено");
    }
}

/// Приземление старого коммита собирает его дерево; затем калитка проверяет
/// новое дерево, где тот же тест ждёт другое значение. Вердикт обязан
/// отражать новое дерево: тест падает. Каталог сборки приземления отдельный.
#[test]
fn the_gate_verdict_comes_from_the_tree_being_checked() {
    let repo = two_defects_repo("gate-target-isolation");

    repo.write("tests/value.rs", TEST_OLD);
    repo.write("src/lib.rs", LIB);
    repo.commit_work("[FIX](cli): значение двойка", "w-003");
    let older = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();

    repo.write("tests/value.rs", TEST_NEW);
    repo.commit_work("[FIX](cli): ожидание тройки", "w-004");

    let landed = repo.tool(&[
        "work",
        "land",
        "w-003",
        "--commit",
        &older,
        "--red-before",
        "value::value_is_two",
    ]);
    assert_eq!(landed.code, 0, "{}", landed.output());

    let tree = repo.beside("newer-tree");
    copy_with_old_mtimes(&repo, &tree);
    let tree = tree.to_str().expect("путь в UTF-8").to_owned();
    let gate = repo.tool(&["gate", &tree]);
    assert_eq!(
        gate.code,
        1,
        "the new tree expects 3 but passed — the old binary was reused: {}",
        gate.output()
    );
    assert!(
        gate.verdict().contains("cargo nextest run"),
        "{}",
        gate.output()
    );

    // Структурное свойство: у приземления и у калитки дерева разные каталоги.
    assert!(repo.path("target/gate-land").is_dir());
    assert!(repo.path("target/gate").is_dir());
}
