//! Сверка версии инструмента с деревом (ADR-2026-048, ADR-2026-076, работы
//! w-tool-version-check и w-tool-tree-compat).
//!
//! Мера дерева — версия dacc-work в Cargo.lock реестра: она объявляет схему
//! записей и журнала, которую сворачивает build.rs. Версия бинарника — его
//! CARGO_PKG_VERSION, единственный источник которого — [`tool_version`].
//! Дерево без Cargo.lock или без записи dacc-work меры не имеет: сверка его не
//! проходит и не отказывает.
//!
//! Мера с версией инструмента сводится чистой функцией [`relate`], а [`drift`]
//! и [`older_tree`] читают из неё два ответа: отказ и «дерево старше». Дерево
//! новее инструмента и дерево другого major — отказ `tool-version-drift`.
//! Дерево старше инструмента, того же major и не ниже [`COMPAT_FLOOR`] — не
//! отказ, но порождённые файлы такого дерева ведёт версия закрепления: их
//! читает закреплённая сборка (`dacc-scan`, `check_crate!`), а их форма может
//! меняться между выпусками. Поэтому инструмент новее дерева не перепорождает
//! их и не судит их свежесть (`regen`, шаги свежести калитки, `status`,
//! `emit`); [`Pinned`] называет такое дерево.

use std::fs;
use std::path::Path;

/// Версия инструмента. Один источник: сверка, `init` (`dacc = "=…"`) и тесты
/// читают её здесь.
///
/// В отладочной сборке её переопределяет переменная `DACC_TEST_TOOL_VERSION`:
/// сквозной тест требует инструмента новее дерева, а выпускать для него второй
/// бинарь незачем. Тесты запускают отладочный бинарь (`CARGO_BIN_EXE_cargo-dacc`
/// собирается профилем теста). В релизной сборке этого кода нет совсем, а не
/// читается и игнорируется: установленный `cargo-dacc` не может подменить свою
/// версию окружением.
#[cfg(debug_assertions)]
pub(crate) fn tool_version() -> String {
    std::env::var(TEST_TOOL_VERSION).unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_owned())
}

/// Версия инструмента (релизная сборка: только версия пакета).
#[cfg(not(debug_assertions))]
pub(crate) fn tool_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// Переменная, подменяющая версию инструмента в отладочной сборке.
#[cfg(debug_assertions)]
const TEST_TOOL_VERSION: &str = "DACC_TEST_TOOL_VERSION";

/// Версия, с которой начинается совместимость инструмента с деревом старше
/// себя: выпуск 1.1 добавил требования к дереву (nextest в калитке, обход всех
/// целей правилами), ветвей для закрепления 1.0 в инструменте нет. Закрепление
/// ниже порога — отказ, как раньше. Порог — не версия ввода правила, и в таблицу
/// `rule_tests.rs` он не входит.
const COMPAT_FLOOR: (u64, u64, u64) = (1, 1, 0);

/// Как мера дерева соотносится с версией инструмента.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Relation {
    /// Версии равны либо сравнить нечего (мера не читается): ничего не меняется.
    Same,
    /// Дерево старше инструмента, того же major и не ниже порога: команды
    /// работают, а порождённое ведёт версия закрепления.
    TreeOlder,
    /// Отказ `tool-version-drift`: текст называет обе версии и шаг.
    Refused(String),
}

/// Сводит версию инструмента и версию дерева (чистая функция). Суффикс
/// пререлиза и сборки в сравнении не участвует: `1.2.0-rc.1` — версия `1.2.0`;
/// версия, которую нельзя прочитать как `major.minor.patch`, меры не даёт.
pub(crate) fn relate(tool: &str, tree: &str) -> Relation {
    let (Some(now), Some(pin)) = (parse_version(tool), parse_version(tree)) else {
        return Relation::Same;
    };
    if now == pin {
        return Relation::Same;
    }
    let versions = format!("the tool runs {tool}, the tree pins dacc-work {tree}");
    if now.0 != pin.0 {
        return Relation::Refused(format!(
            "{versions}: the major versions differ, and the tool works only with a tree of its own major — install the cargo-dacc of the tree's major or move the registry onto the tool's version"
        ));
    }
    if pin > now {
        return Relation::Refused(format!(
            "{versions}: the tree is newer than the tool — install cargo-dacc {tree} or newer of the same major"
        ));
    }
    if pin < COMPAT_FLOOR {
        let (major, minor, patch) = COMPAT_FLOOR;
        return Relation::Refused(format!(
            "{versions}: the pin is below {major}.{minor}.{patch}, from which the tool works with an older tree — move the registry onto {major}.{minor}.{patch} or newer (raise the dacc pin and run cargo update)"
        ));
    }
    Relation::TreeOlder
}

/// Как дерево `root` соотносится с инструментом; без меры дерева — [`Relation::Same`].
fn relation(root: &Path) -> Relation {
    tree_version(root).map_or(Relation::Same, |tree| relate(&tool_version(), &tree))
}

/// Текст отказа о расхождении версий; `None` — сверка сошлась, дерево старше
/// инструмента в допустимых пределах или меры нет.
pub(crate) fn drift(root: &Path) -> Option<String> {
    match relation(root) {
        Relation::Refused(text) => Some(text),
        Relation::Same | Relation::TreeOlder => None,
    }
}

/// Дерево старше инструмента в допустимых пределах: порождённые файлы такого
/// дерева ведёт версия закрепления.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Pinned {
    /// Версия инструмента.
    pub(crate) tool: String,
    /// Версия `dacc-work` в `Cargo.lock` дерева.
    pub(crate) tree: String,
}

impl Pinned {
    /// Кому принадлежат порождённые файлы, с обеими версиями: общая часть строк всех команд.
    pub(crate) fn follows(&self) -> String {
        format!(
            "follow the pinned version {} (the tool is {})",
            self.tree, self.tool
        )
    }
}

/// `Some`, если дерево `root` старше инструмента в допустимых пределах.
pub(crate) fn older_tree(root: &Path) -> Option<Pinned> {
    let tree = tree_version(root)?;
    let tool = tool_version();
    (relate(&tool, &tree) == Relation::TreeOlder).then_some(Pinned { tool, tree })
}

/// Версия dacc-work из Cargo.lock дерева; `None` — меры нет.
pub(crate) fn tree_version(root: &Path) -> Option<String> {
    lock_version(&fs::read_to_string(root.join("Cargo.lock")).ok()?)
}

/// Версия dacc-work из текста Cargo.lock; `None` — записи нет. Читает только
/// таблицы `[[package]]`: любой другой заголовок (`[[patch.unused]]`, `[metadata]`)
/// снимает разбор записи, потому что у замены путей, не использованной графом,
/// те же ключи `name` и `version`, но это не пакет дерева.
pub(crate) fn lock_version(text: &str) -> Option<String> {
    let mut in_package = false;
    let mut is_dacc_work = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_package = trimmed == "[[package]]";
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

/// Ручки ослабления, введённые в 1.2.0 (`loosening`: долг линтов и корневые атрибуты линтов, файлы
/// правил качества и таблицы `lints`, добавочные шаги калитки, `tests_floor`, `harness_false_targets`,
/// `commit_test_profile`): введены в 1.2.0. Ручки 1.0 и 1.1 судят по `LOOSENING_SINCE`. Одна константа
/// на все ручки 1.2: их ввёл один выпуск, а судит их одно место (`loosening::knobs`). Действует только
/// на суд задним числом (`Judgement::History`: диапазон сообщений, push-check, перепроверка журнала); создаваемый коммит и свежее приземление
/// судят без неё (`Judgement::Fresh`).
pub(crate) const LOOSENING_1_2_KNOBS_SINCE: (u64, u64, u64) = (1, 2, 0);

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
    use dacc_core::test_helpers::ScenarioDir;

    fn repo_with_lock(name: &str, text: &str) -> ScenarioDir {
        let root = ScenarioDir::in_temp(&format!("version-{name}"));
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

    /// Ответ сверки одним словом, чтобы таблица читалась.
    fn word(relation: &Relation) -> &'static str {
        match relation {
            Relation::Same => "same",
            Relation::TreeOlder => "older",
            Relation::Refused(_) => "refused",
        }
    }

    /// Таблица сверки пары версий (инструмент, дерево). Порог совместимости — 1.1.0.
    #[test]
    fn the_relation_table() {
        let table = [
            // Равны.
            ("1.1.0", "1.1.0", "same"),
            ("2.0.0", "2.0.0", "same"),
            // Дерево новее инструмента: отказ в любом разряде.
            ("1.1.0", "1.1.1", "refused"),
            ("1.1.0", "1.2.0", "refused"),
            ("1.1.9", "1.2.0", "refused"),
            // Дерево старше, того же major, не ниже порога: работает.
            ("1.1.1", "1.1.0", "older"),
            ("1.2.0", "1.1.0", "older"),
            ("1.9.9", "1.1.0", "older"),
            ("1.2.0", "1.1.7", "older"),
            ("1.3.0", "1.2.0", "older"),
            // Ниже порога: отказ, как раньше.
            ("1.1.0", "1.0.9", "refused"),
            ("1.2.0", "1.0.0", "refused"),
            ("1.9.0", "1.0.5", "refused"),
            // Другой major в обе стороны, в том числе выше и ниже порога.
            ("2.0.0", "1.9.0", "refused"),
            ("2.0.0", "1.1.0", "refused"),
            ("1.1.0", "2.0.0", "refused"),
            ("1.1.0", "0.6.0", "refused"),
            ("1.1.0", "0.0.1", "refused"),
            // Пререлиз сравнивается числовой частью: `1.2.0-rc.1` — это `1.2.0`.
            ("1.2.0", "1.2.0-rc.1", "same"),
            ("1.2.0-rc.1", "1.2.0", "same"),
            ("1.2.0", "1.1.0-rc.2", "older"),
            ("1.1.0", "1.2.0-rc.1", "refused"),
            ("1.2.0+build.5", "1.1.0", "older"),
            // Версия, которой не прочитать, меры не даёт: не отказ.
            ("1.2.0", "unknown", "same"),
            ("1.2.0", "1.1", "same"),
            ("1.2.0", "", "same"),
            ("main", "1.1.0", "same"),
        ];
        for (tool, tree, want) in table {
            assert_eq!(word(&relate(tool, tree)), want, "tool {tool}, tree {tree}");
        }
    }

    /// Отказ называет обе версии и шаг исправления; причина у каждого вида своя.
    #[test]
    fn every_refusal_names_both_versions_and_its_cause() {
        let text = |tool: &str, tree: &str| match relate(tool, tree) {
            Relation::Refused(text) => text,
            other @ (Relation::Same | Relation::TreeOlder) => {
                panic!("tool {tool}, tree {tree}: {other:?}")
            }
        };
        let newer = text("1.1.0", "1.2.0");
        assert!(newer.contains("the tool runs 1.1.0"), "{newer}");
        assert!(newer.contains("dacc-work 1.2.0"), "{newer}");
        assert!(newer.contains("newer than the tool"), "{newer}");
        assert!(newer.contains("install cargo-dacc 1.2.0"), "{newer}");
        let major = text("1.1.0", "0.6.0");
        assert!(major.contains("dacc-work 0.6.0"), "{major}");
        assert!(major.contains("major"), "{major}");
        let below = text("1.2.0", "1.0.0");
        assert!(below.contains("the tool runs 1.2.0"), "{below}");
        assert!(below.contains("dacc-work 1.0.0"), "{below}");
        assert!(below.contains("below 1.1.0"), "{below}");
        assert!(below.contains("move the registry onto 1.1.0"), "{below}");
    }

    /// `drift` и `older_tree` читают закрепление из `Cargo.lock` и версию инструмента из
    /// `tool_version`, а не из константы. Случай «старше» таблица держит чистой функцией, а
    /// сквозной тест и тесты бинаря — с подменой версии инструмента.
    #[test]
    fn drift_and_older_tree_follow_the_lock() {
        let tool = tool_version();
        let (major, minor, patch) = parse_version(&tool).expect("версия инструмента");
        let lock = |version: &str| {
            format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
        };
        // Другой major — отказ, а не «старше».
        let root = repo_with_lock("older-0", &lock("0.0.1"));
        assert!(drift(&root).is_some());
        assert_eq!(older_tree(&root), None);
        // Равное закрепление: ни отказа, ни «старше».
        let root = repo_with_lock("older-same", &lock(&tool));
        assert!(drift(&root).is_none());
        assert_eq!(older_tree(&root), None);
        // Закрепление новее: отказ, «старше» нет.
        let newer = format!("{major}.{minor}.{}", patch + 1);
        let root = repo_with_lock("older-newer", &lock(&newer));
        assert!(drift(&root).is_some(), "{newer}");
        assert_eq!(older_tree(&root), None);
    }

    /// Строка о закреплении называет обе версии и не советует `emit`.
    #[test]
    fn the_pinned_line_names_both_versions() {
        let pinned = Pinned {
            tool: "1.2.0".to_owned(),
            tree: "1.1.0".to_owned(),
        };
        let line = pinned.follows();
        assert!(line.contains("pinned version 1.1.0"), "{line}");
        assert!(line.contains("the tool is 1.2.0"), "{line}");
        assert!(!line.contains("emit"), "{line}");
    }

    /// `[[patch.unused]]` — не запись пакета: замена путей, не использованная
    /// графом, оставляет в `Cargo.lock` запись `dacc-work` с версией крейта на
    /// диске, и свежий `generate-lockfile` проекта без реестра читался бы как
    /// проект с `dacc-work` (находка v-project-init).
    #[test]
    fn an_unused_patch_is_not_a_package() {
        let lock = "version = 4\n\n[[package]]\nname = \"proj\"\nversion = \"0.1.0\"\n\n\
                    [[patch.unused]]\nname = \"dacc-work\"\nversion = \"1.1.0\"\n";
        assert_eq!(lock_version(lock), None);
        let root = repo_with_lock("patch-unused", lock);
        assert_eq!(tree_version(&root), None);
        assert!(drift(&root).is_none());
        assert_eq!(older_tree(&root), None);
        // Пакет, объявленный до таблицы замены, читается, а замена после него не мешает.
        let both = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.1.0\"\n\n\
                    [[patch.unused]]\nname = \"dacc-work\"\nversion = \"9.9.9\"\n";
        assert_eq!(lock_version(both).as_deref(), Some("1.1.0"));
        // Любой другой заголовок снимает разбор записи: версия за ним — не версия пакета.
        let metadata = "version = 4\n\n[[package]]\nname = \"dacc-work\"\n\n\
                        [metadata]\nversion = \"7.7.7\"\n";
        assert_eq!(lock_version(metadata), None);
    }

    /// Четыре части — не версия `major.minor.patch`: лишняя часть не отбрасывается, а отказывает
    /// (`parts.next().is_none()`).
    #[test]
    fn a_version_with_a_fourth_part_is_not_a_version() {
        assert_eq!(parse_version("1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("1.2.3.4"), None);
        assert_eq!(parse_version("1.2.3.4-dev"), None);
        assert_eq!(parse_version("1.2.3.x"), None);
    }
}
