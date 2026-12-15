//! Ослабление храповика — названный переход (ADR-2026-061, решение 61).
//!
//! Храповик правил о форме дерева и пол атак ослабляет любой, кто правит
//! репозиторий, и сборка остаётся зелёной. Ослабление видно только в паре
//! состояний, поэтому коммит сравнивается со своим родителем. Ручки:
//!
//! - строка `dacc.allow` добавлена или её мера выросла;
//! - параметр меры в `dacc.rules` вырос, мера сменилась или правило исчезло; у меры с шаблоном —
//!   область уже, шаблон ловит меньше, `production_only` стал true; у `MarkerNear` ещё окно
//!   шире и пометка, не продолжающая прежнюю; у `RequiredAttr` любая смена атрибута, кроме
//!   другой раскладки тех же токенов; у `PatternInventory` режим из `exact` в `ratchet-down`
//!   (рост закрепления и новое закрепление — строки `dacc.allow`, ручка выше; ручки называет
//!   мера, `dacc_rules::MeasureBuf::loosened_by`); охват правила (`dacc_rules::Rule::loosened_by`):
//!   убранный член или переход от всех членов к списку, убранный включающий шаблон области,
//!   добавленное исключение или переход от всех файлов к области; тестовые пути правила — добавленный
//!   шаблон или переход от пустого поля к списку (больше тестовых файлов — меньше судимого кода) и
//!   переписанный шаблон; предел в байтах у `FileBytes` — число, как предел строк;
//! - вызов `check_crate!(` пропал из корня члена рабочего пространства;
//! - компонент переведён с `RulesEntry::Macro` на `RulesEntry::Exempt`;
//! - `doctest_floor` в `dacc.toml` снижен;
//! - `debt_capacity` в `dacc.toml` вырос или снят (добавление — ужесточение);
//! - `commit_test_profile` в `dacc.toml` введён или сменён (ярус коммита гоняет тесты профиля, а не
//!   все; снятие ключа — ужесточение, ADR-2026-084);
//! - `review_binding_through` в `dacc.toml` введён или перенесён вперёд, не к предку прежней
//!   (граница, до которой приземления не судятся по привязке ревью; снятие и перенос назад —
//!   ужесточение, ADR-2026-080);
//! - право записи `admission!` стало true или появился профиль с правом;
//! - срок заявки `intake!` продлён (`due` позже прежнего) или открытая запись
//!   заявки удалена (открытая заявка уходит из реестра только исходом);
//! - объявленный уровень подсистемы в `level!` понижен или запись уровня
//!   удалена (повышение свободно: калитка потребует выполненных требований);
//! - добавочный шаг калитки в `dacc.toml` (`extra_steps`, `step_<имя>_*`) убран из списка, его
//!   команда изменена, ярус понижен (commit → land → nightly), тайм-аут вырос или снят,
//!   закреплённая версия инструмента изменена или снята (добавление шага, повышение яруса,
//!   меньший тайм-аут и новая закреплённая версия ужесточают, ADR-2026-082);
//! - `derived_paths` в `dacc.toml` получил путь, которого не было (различие в
//!   нём больше не обесценивает проверку `review!`, привязанную к дереву);
//! - число строк с меткой долга линтов или корневых `#![expect(`, `#![allow(` и `#![cfg_attr(`
//!   выросло (считает `git grep -c`, работа w-lints-standard; ручка включена, когда в родителе есть
//!   таблица `[workspace.lints.clippy]` или `[lints.clippy]` вне каталога реестра; уменьшение свободно);
//! - размеченный блок Upgrade notes в `CHANGELOG.md` был в родителе, а в коммите
//!   его нет (шаг калитки `changelog` судит выпуски не старше самого старого
//!   блока, и снятый блок сужает, что судится; добавить блок свободно).
//!
//! Ужесточение свободно. Ослабляющий коммит несёт трейлер
//! `Dacc-Loosen: <причина>`; без него (или с пустой причиной) — отказ
//! `loosening-unstated`, который называет ручки.
//!
//! Правило одно на все пути: хук commit-msg сравнивает индекс с HEAD, `msg-check --range` — каждый
//! коммит диапазона с его родителем, приземление (`land_rights`) — приземляемый коммит и коммиты
//! работы, пересмотр журнала — коммиты, внёсшие границу. Корневой коммит не ослабляет ничего:
//! сравнивать не с чем. Слияние сравнивается не с одним из родителей, а с опорным деревом —
//! автоматическим слиянием родителей ([`self::reference`], работа w-merge-loosening): ручки слияния —
//! то, чем его дерево шире опорного, по каждой ручке перечня, теми же функциями, что у обычного
//! коммита. Слияние без правок при разрешении ничего не даёт; что стороны внесли своими коммитами,
//! судится в них; слияние, разрешённое в сторону, ответвлённую до снятия права или ужесточения
//! границы, возвращает снятое, и это ручка слияния. Файл в конфликте сравнивается с каждым
//! родителем (ручки — объединение), без `git merge-tree` — всё слияние (отказ это говорит).
//! Слияние, которое делается (индекс при `MERGE_HEAD`), судит хук тем же правилом.
//!
//! Правило не судит историю задним числом: в диапазоне оно применяется к
//! коммиту, чей Cargo.lock закрепляет dacc-work версии не ниже версии ввода
//! правила, 1.0.0 (`version::LOOSENING_SINCE`: она своя у правила и не растёт с
//! выпусками). Нет Cargo.lock, записи или читаемой версии — правило
//! применяется. Коммит, который создаётся, судится без условий.

mod admission;
mod changelog;
mod commit_test_profile;
mod cutoff;
mod debt_capacity;
mod derived_paths;
mod extra_steps;
mod grants;
mod intake;
mod level;
mod lint_debt;
mod reference;
mod review_through;

pub(crate) use cutoff::resolve as resolve_cutoff;
pub(crate) use cutoff::KEY as CUTOFF_KEY;
pub(crate) use grants::{journal_events, unlanded_grant, work_grants};
pub(crate) use review_through::commit_knobs as review_through_knobs;

use crate::code;
use crate::config::Config;
use crate::gate::call_scan::calls_check_crate;
use crate::git;
use crate::message::Problem;
use crate::record::{field_value, flat, record_fields};
use crate::workspace;
use dacc_rules::{AllowEntry, Rule};
use reference::{Reference, Scope};
use std::path::Path;

/// Сколько ручек называть в тексте отказа.
const NAMED_KNOBS: usize = 5;

/// Ключ трейлера причины ослабления.
const LOOSEN_TRAILER: &str = "Dacc-Loosen:";

/// Ручка: настройка родителя не разбирается, и коммит, который её меняет, ослабляет неведомое.
const UNREAD_PARENT: &str = "settings at the parent are not read (dacc.toml)";

/// Проекция правил в корне дерева и список исключений в каталоге члена.
const RULES_FILE: &str = "dacc.rules";
const ALLOW_FILE: &str = "dacc.allow";

/// Отказ коммита, который ослабляет храповик без названной причины.
///
/// `tree` — дерево проверки: пустая строка — индекс (коммит создаётся), иначе
/// ревизия коммита диапазона. `Err` — состояния нечем прочитать: гарантия не
/// молчит там, где не может проверить.
#[dacc_derive::governed_by("adr-2026-061")]
pub fn problem(
    dir: &Path,
    tree: &str,
    config: &Config,
    text: &str,
) -> Result<Option<Problem>, String> {
    if !tree.is_empty()
        && crate::version::commit_pins_tool_below(dir, tree, crate::version::LOOSENING_SINCE)
    {
        return Ok(None);
    }
    let reasons: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix(LOOSEN_TRAILER))
        .map(str::trim)
        .collect();
    if reasons.iter().any(|reason| !reason.is_empty()) {
        return Ok(None);
    }
    let knobs = judged(dir, tree, config)?;
    if knobs.is_empty() {
        return Ok(None);
    }
    let more = knobs.len().saturating_sub(NAMED_KNOBS);
    let mut named = knobs
        .iter()
        .take(NAMED_KNOBS)
        .cloned()
        .collect::<Vec<_>>()
        .join("; ");
    if more > 0 {
        named.push_str(&format!("; and {more} more"));
    }
    let state = if reasons.is_empty() {
        "no"
    } else {
        "an empty-reason"
    };
    Ok(Some(Problem {
        code: code::LOOSENING_UNSTATED,
        text: format!(
            "the commit loosens the ratchet ({named}) and carries {state} {LOOSEN_TRAILER} <reason> trailer (ADR-2026-061)"
        ),
    }))
}

/// Ручки, которые коммит ослабляет; приземление работы (`work land`) сверяет их с правом loosen
/// профиля. Обычный коммит сравнивается с родителем, слияние — с автоматическим слиянием родителей
/// ([`self::reference`]). Пусто — коммит ничего не ослабляет или сравнивать не с чем (корневой коммит).
/// Дерево коммита читается вместе с его настройкой.
pub fn commit_knobs(dir: &Path, commit: &str) -> Result<Vec<String>, String> {
    if git::parents(dir, commit).is_empty() {
        return Ok(Vec::new());
    }
    judged(dir, commit, &Config::read_tree(dir, commit)?)
}

/// Ручки дерева `tree` (пустая строка — индекс) против опорного состояния ([`self::reference`]). Единая
/// функция суда: по ней судят хук, диапазонная проверка и приземление; выдачи прав и граница для
/// покрытия приземлением (`grants::introduced`) считаются по тому же состоянию и тем же ручкам.
fn judged(dir: &Path, tree: &str, config: &Config) -> Result<Vec<String>, String> {
    let scope = Scope::All(config);
    let reference = if tree.is_empty() {
        reference::of_index(dir, &scope)?
    } else {
        reference::of_commit(dir, tree, &scope)?
    };
    let mut out = knobs(dir, tree, &reference, config)?;
    // Приписка одна и у первой ручки: отказ называет первые ручки, и она не потеряется.
    if let (Some(note), Some(first)) = (reference.note(), out.first_mut()) {
        first.push_str(note);
    }
    Ok(out)
}

/// Сторона сравнения: дерево коммита (или индекс) и состояние, с которым оно сравнивается.
struct Sides<'a> {
    dir: &'a Path,
    /// Спецификация дерева коммита: пустая строка — индекс.
    now: &'a str,
    /// Коммит или дерево «до»: родитель, опорное дерево слияния или родитель слияния.
    parent: &'a str,
}

impl Sides<'_> {
    /// Файл в дереве коммита; `None` — файла нет.
    fn after(&self, path: &str) -> Option<String> {
        git::read(self.dir, &["show", &format!("{}:{path}", self.now)])
    }

    /// Файл в дереве родителя; `None` — файла нет.
    fn before(&self, path: &str) -> Option<String> {
        git::read(self.dir, &["show", &format!("{}:{path}", self.parent)])
    }
}

/// Все ослабленные ручки коммита, названные человеку: по каждому сравнению опорного состояния,
/// без повторов.
fn knobs(
    dir: &Path,
    tree: &str,
    reference: &Reference,
    config: &Config,
) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for compared in reference.compared(dir, tree)? {
        let sides = Sides {
            dir,
            now: tree,
            parent: &compared.before,
        };
        for knob in knobs_in(&sides, config, &compared.changed)? {
            if !out.contains(&knob) {
                out.push(knob);
            }
        }
    }
    Ok(out)
}

/// Ручки одного сравнения: `changed` — изменённые пути.
fn knobs_in(sides: &Sides, config: &Config, changed: &[String]) -> Result<Vec<String>, String> {
    let (dir, parent) = (sides.dir, sides.parent);
    let mut out = Vec::new();
    for path in changed {
        if path == RULES_FILE {
            out.extend(rules_knobs(sides, path)?);
        } else if path.rsplit('/').next() == Some(ALLOW_FILE) {
            out.extend(allow_knobs(sides, path)?);
        }
    }
    out.extend(component_knobs(sides, config, changed));
    out.extend(call_knobs(sides, config, changed));
    out.extend(
        admission::knobs(sides, config, changed)
            .iter()
            .map(admission::Grant::text),
    );
    out.extend(intake::knobs(sides, config, changed));
    out.extend(level::knobs(sides, config, changed));
    out.extend(changelog::knobs(sides, changed));
    out.extend(lint_debt::knobs(sides, &config.doc, changed)?);
    if changed.iter().any(|path| path == crate::layout::CONFIG) {
        // Пол родителя, не заданный явно, — умолчание, а не принятый предел:
        // его первая явная запись ничего не снижает. Настройка родителя, которую нынешний
        // разбор не принимает (ключ, переименованный позже), — сама ручка: что она скрывает
        // (пол, границу, ёмкость долга), не узнать, и коммит, который её чинит, требует
        // `Dacc-Loosen` и держателя loosen, а не отказывает `tree-not-read`.
        let old = Config::read_tree(dir, parent).unwrap_or_else(|_| {
            out.push(UNREAD_PARENT.to_owned());
            Config::default()
        });
        if old.doctest_floor_exact && config.doctest_floor < old.doctest_floor {
            out.push(format!(
                "doctest_floor lowered: {} -> {}",
                old.doctest_floor, config.doctest_floor
            ));
        }
        out.extend(cutoff::knobs(dir, &old, config));
        out.extend(review_through::knobs(dir, &old, config));
        out.extend(commit_test_profile::knobs(&old, config));
        out.extend(debt_capacity::knobs(&old, config));
        out.extend(derived_paths::knobs(&old, config));
        out.extend(extra_steps::knobs(&old, config));
    }
    Ok(out)
}

/// Строки `dacc.allow`: добавленные и с выросшей мерой.
fn allow_knobs(sides: &Sides, path: &str) -> Result<Vec<String>, String> {
    let read = |text: Option<String>| {
        dacc_rules::parse_allow(&text.unwrap_or_default())
            .map_err(|error| format!("{path}: {error}"))
    };
    let before: Vec<AllowEntry> = read(sides.before(path))?;
    let after: Vec<AllowEntry> = read(sides.after(path))?;
    let mut out = Vec::new();
    for entry in &after {
        let old = before
            .iter()
            .find(|old| old.rule == entry.rule && old.path == entry.path);
        match old {
            None => out.push(format!(
                "dacc.allow entry added: {path} {} {} ({})",
                entry.rule, entry.path, entry.measure
            )),
            Some(old) if entry.measure > old.measure => out.push(format!(
                "dacc.allow measure raised: {path} {} {} {} -> {}",
                entry.rule, entry.path, old.measure, entry.measure
            )),
            Some(_) => {}
        }
    }
    Ok(out)
}

/// Правила `dacc.rules`: удалённые и с ослабленной мерой или охватом. Что в мере ослабляет правило,
/// говорит сама мера (`MeasureBuf::loosened_by`): выросший предел, другой вид меры, область уже,
/// шаблон, который ловит меньше, `production_only` из false в true, у `MarkerNear` — окно шире и
/// другая пометка, у `RequiredAttr` — другой атрибут, у `PatternInventory` — режим из `exact` в
/// `ratchet-down`. Охват и тестовые пути правила (`Rule::loosened_by`): убранный член или переход от
/// всех членов к списку, область уже или переход от всех файлов к области, добавленный или
/// переписанный шаблон тестовых путей.
fn rules_knobs(sides: &Sides, path: &str) -> Result<Vec<String>, String> {
    let read = |text: Option<String>| {
        dacc_rules::parse_rules(&text.unwrap_or_default())
            .map_err(|error| format!("{path}: {error}"))
    };
    let before: Vec<Rule> = read(sides.before(path))?;
    let after: Vec<Rule> = read(sides.after(path))?;
    let mut out = Vec::new();
    for old in &before {
        let Some(new) = after.iter().find(|new| new.id == old.id) else {
            out.push(format!("dacc.rules rule removed: {}", old.id));
            continue;
        };
        for loosening in old.loosened_by(new) {
            out.push(format!(
                "dacc.rules {}: {} {}",
                loosening.knob, old.id, loosening.detail
            ));
        }
    }
    Ok(out)
}

/// Компоненты, переведённые с Macro на Exempt. Член опознаётся по полю
/// `member`, а не по имени файла: переименование записи не прячет перевод.
fn component_knobs(sides: &Sides, config: &Config, changed: &[String]) -> Vec<String> {
    let prefix = format!("{}/component/", config.doc);
    let entries = |read: &dyn Fn(&str) -> Option<String>| -> Vec<(String, String, Entry)> {
        changed
            .iter()
            .filter(|path| path.starts_with(&prefix) && path.ends_with(".rs"))
            .filter_map(|path| {
                let (member, entry) = entry_of(&read(path)?)?;
                Some((path.clone(), member, entry))
            })
            .collect()
    };
    let before = entries(&|path| sides.before(path));
    let after = entries(&|path| sides.after(path));
    let mut out = Vec::new();
    for (path, member, entry) in &after {
        let was_macro = before
            .iter()
            .any(|(_, old, entry)| old == member && *entry == Entry::Macro);
        if *entry == Entry::Exempt && was_macro {
            out.push(format!("component exempted: {path} (member {member})"));
        }
    }
    out
}

/// Вход правил в записи компонента.
#[derive(PartialEq)]
enum Entry {
    Macro,
    Exempt,
}

/// Член и вход правил записи компонента; `None` — запись не разобрать.
fn entry_of(record: &str) -> Option<(String, Entry)> {
    let fields = record_fields(record);
    let member = field_value(&fields, "member")?.rsplit("::").next()?.trim();
    let rules = flat(field_value(&fields, "rules")?);
    let name = rules.split('{').next().unwrap_or("");
    let entry = if name.ends_with("RulesEntry::Macro") {
        Entry::Macro
    } else if name.ends_with("RulesEntry::Exempt") {
        Entry::Exempt
    } else {
        return None;
    };
    Some((member.to_owned(), entry))
}

/// Члены, у которых вызов `check_crate!(` в корне стоял и пропал. Члены — из
/// снимка рабочего пространства родителя; нет снимка — членов не назвать.
fn call_knobs(sides: &Sides, config: &Config, changed: &[String]) -> Vec<String> {
    let snapshot = format!("{}/{}", config.doc, workspace::FILE);
    let Some(old_members) = sides.before(&snapshot).map(|text| members(&text)) else {
        return Vec::new();
    };
    let snapshot_changed = changed.contains(&snapshot);
    let new_members = if snapshot_changed {
        sides.after(&snapshot).map(|text| members(&text))
    } else {
        Some(old_members.clone())
    }
    .unwrap_or_default();
    let mut out = Vec::new();
    for (name, dir, root) in &old_members {
        let was = format!("{dir}/{root}");
        if !snapshot_changed && !changed.contains(&was) {
            continue;
        }
        if !sides
            .before(&was)
            .is_some_and(|text| calls_check_crate(&text))
        {
            continue;
        }
        let now = new_members
            .iter()
            .find(|(new, _, _)| new == name)
            .map(|(_, dir, root)| format!("{dir}/{root}"));
        if !now.is_some_and(|path| sides.after(&path).is_some_and(|t| calls_check_crate(&t))) {
            out.push(format!("check_crate!( removed: {was} (member {name})"));
        }
    }
    out
}

/// Члены снимка: имя, каталог и корневой файл; член без корня (`-`) пропущен.
fn members(snapshot: &str) -> Vec<(String, String, String)> {
    snapshot
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let (name, dir, root) = (fields.next()?, fields.next()?, fields.next()?);
            (root != "-").then(|| (name.to_owned(), dir.to_owned(), root.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::parse_version;

    /// Вызов находят только в коде.
    #[test]
    fn the_call_is_found_only_in_code() {
        assert!(calls_check_crate("dacc::check_crate!();"));
        assert!(calls_check_crate("// x\ncheck_crate!()"));
        assert!(!calls_check_crate("// dacc::check_crate!();"));
        assert!(!calls_check_crate("/* a /* b */ check_crate!( */"));
        assert!(!calls_check_crate("let s = \"check_crate!(\";"));
        assert!(!calls_check_crate("my_check_crate!();"));
    }

    /// Версия сравнивается по числам, суффикс отбрасывается.
    #[test]
    fn version_is_compared_semantically() {
        assert_eq!(parse_version("0.7.0-dev"), Some((0, 7, 0)));
        assert!(parse_version("0.10.0") > parse_version("0.9.9"));
        assert_eq!(parse_version("0.7"), None);
    }

    /// Запись компонента читается по имени входа, а не по тексту причины.
    #[test]
    fn component_entry_is_read_by_name() {
        let exempt = "component!(\"c-a\",\n member: crate::workspace::a,\n rules: RulesEntry::Exempt { reason: NonEmptyStr::new(\"RulesEntry::Macro\") },\n);";
        let macro_ =
            "component!(\"c-a\",\n member: crate::workspace::a,\n rules: RulesEntry::Macro,\n);";
        assert!(matches!(entry_of(exempt), Some((m, Entry::Exempt)) if m == "a"));
        assert!(matches!(entry_of(macro_), Some((m, Entry::Macro)) if m == "a"));
        assert!(entry_of("component!(\"c-a\")").is_none());
    }
}
