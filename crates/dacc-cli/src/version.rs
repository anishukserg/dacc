//! Сверка версии инструмента с деревом (ADR-2026-048, работа
//! w-tool-version-check).
//!
//! Мера дерева — версия dacc-work в Cargo.lock реестра: она объявляет схему
//! записей и журнала, которую сворачивает build.rs. Версия бинарника — его
//! CARGO_PKG_VERSION. Расхождение в обе стороны — отказ мутирующих команд и
//! калитки с кодом tool-version-drift; дерево без Cargo.lock сверки не
//! проходит и не отказывает.

use std::fs;
use std::path::Path;

/// Текст отказа о расхождении версий; `None` — сверка сошлась или меры нет.
pub(crate) fn drift(root: &Path) -> Option<String> {
    let tree = tree_version(root)?;
    let tool = env!("CARGO_PKG_VERSION");
    (tree != tool).then(|| {
        format!(
            "the tool runs {tool}, the tree pins dacc-work {tree}: reinstall cargo-dacc or move the registry onto the tool's version"
        )
    })
}

/// Версия dacc-work из Cargo.lock дерева; `None` — меры нет.
fn tree_version(root: &Path) -> Option<String> {
    lock_version(&fs::read_to_string(root.join("Cargo.lock")).ok()?)
}

/// Версия dacc-work из текста Cargo.lock; `None` — записи нет.
pub(crate) fn lock_version(text: &str) -> Option<String> {
    let mut in_package = false;
    let mut is_dacc_work = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "[[package]]" {
            in_package = true;
            is_dacc_work = false;
            continue;
        }
        if !in_package {
            continue;
        }
        if trimmed == "name = \"dacc-work\"" {
            is_dacc_work = true;
            continue;
        }
        if is_dacc_work {
            if let Some(version) = trimmed.strip_prefix("version = \"") {
                return Some(version.trim_end_matches('"').to_owned());
            }
        }
    }
    None
}

// Версии ввода правил.
//
// Правило, которое судит коммит диапазона по закреплению дерева, не имеет
// обратной силы: у него есть версия ввода, выпуск, в котором оно появилось, и
// коммит, чей Cargo.lock закрепляет dacc-work ниже неё, правилом не судится.
//
// Версия ввода — свойство правила и не меняется никогда; выпуск ничего не
// поднимает. Общая константа «следующего выпуска», которую поднимал выпуск
// разом, снимала бы с дерева правила, которые его уже судили, как только дерево
// может быть старше инструмента: закрепление 1.1 под инструментом 1.2 перестало
// бы проверяться правилом об ослаблении. Новое правило объявляет здесь свою
// константу с версией выпуска, в котором оно вводится, и называет её в своём
// вызове `commit_pins_tool_below`; общей константы у двух правил нет. Тест в
// `version/rule_tests.rs` держит таблицу: значения, вызовы и объявления.

/// Ослабление храповика правил (`loosening`): введено в 1.0.0.
pub(crate) const LOOSENING_SINCE: (u64, u64, u64) = (1, 0, 0);

/// Расследование без кода (`inquiry`): введено в 1.0.0.
pub(crate) const INQUIRY_NO_CODE_SINCE: (u64, u64, u64) = (1, 0, 0);

/// Перепроверка журнала в диапазоне (`gate::journal_range`: приземления и
/// приземления из истории): введена в 1.0.0.
pub(crate) const JOURNAL_RANGE_SINCE: (u64, u64, u64) = (1, 0, 0);

/// Дерево коммита закрепляет dacc-work ниже `from`: коммит сделан до правила,
/// вступившего в силу с этой версией, и правило его не судит (без обратной
/// силы). Нет Cargo.lock, записи или читаемой версии — не старше: правило
/// применяется.
pub(crate) fn commit_pins_tool_below(dir: &Path, commit: &str, from: (u64, u64, u64)) -> bool {
    crate::git::read(dir, &["show", &format!("{commit}:Cargo.lock")])
        .and_then(|lock| lock_version(&lock))
        .and_then(|version| parse_version(&version))
        .is_some_and(|version| version < from)
}

/// `major.minor.patch`; суффикс пререлиза и сборки отбрасывается.
pub(crate) fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(|part| part.parse::<u64>().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

#[cfg(test)]
mod rule_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo_with_lock(name: &str, text: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir()
            .join("dacc-cli")
            .join(format!("version-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("Cargo.lock"), text).unwrap();
        root
    }

    /// Версия читается из записи dacc-work, а не из первой попавшейся.
    #[test]
    fn tree_version_reads_the_dacc_work_entry() {
        let root = repo_with_lock(
            "reads",
            "version = 4\n\n[[package]]\nname = \"aaa\"\nversion = \"9.9.9\"\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.2.3\"\n",
        );
        assert_eq!(tree_version(&root), Some("1.2.3".to_owned()));
        assert!(drift(&root).is_some());
    }

    /// Проект на одном фасаде: `Cargo.lock` из реестра крейтов, `dacc-work` — зависимость
    /// фасада, а не прямая. Версия читается из записи `dacc-work`, не из записи `dacc`.
    #[test]
    fn a_facade_only_lock_is_read_by_the_dacc_work_entry() {
        let root = repo_with_lock(
            "facade",
            "version = 4\n\n[[package]]\nname = \"chrono\"\nversion = \"0.4.38\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n\
             [[package]]\nname = \"dacc\"\nversion = \"1.1.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\ndependencies = [\n \"dacc-work\",\n]\n\n\
             [[package]]\nname = \"dacc-work\"\nversion = \"1.1.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n\
             [[package]]\nname = \"registry\"\nversion = \"0.1.0\"\ndependencies = [\n \"chrono\",\n \"dacc\",\n]\n",
        );
        assert_eq!(tree_version(&root), Some("1.1.1".to_owned()));
    }

    /// Проект сразу после `cargo dacc init`, пока замок не обновлён: `Cargo.lock` есть, но записи
    /// `dacc-work` в нём нет. Меры нет — сверка версии не отказывает (решение 75).
    #[test]
    fn a_lock_without_the_dacc_work_entry_does_not_drift() {
        let root = repo_with_lock(
            "no-entry",
            "version = 4\n\n[[package]]\nname = \"proj\"\nversion = \"0.1.0\"\n",
        );
        assert_eq!(tree_version(&root), None);
        assert!(drift(&root).is_none());
    }

    /// Дерево без lock сверки не проходит: меры нет и отказа нет.
    #[test]
    fn a_tree_without_the_measure_does_not_drift() {
        let root = repo_with_lock("absent", "");
        fs::remove_file(root.join("Cargo.lock")).unwrap();
        assert_eq!(tree_version(&root), None);
        assert!(drift(&root).is_none());
    }
}
