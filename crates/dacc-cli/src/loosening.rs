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
//! - `review_binding_through` в `dacc.toml` введён или перенесён вперёд, не к предку прежней
//!   (граница, до которой приземления не судятся по привязке ревью; снятие и перенос назад —
//!   ужесточение, ADR-2026-080);
//! - право записи `admission!` стало true или появился профиль с правом;
//! - срок заявки `intake!` продлён (`due` позже прежнего) или открытая запись
//!   заявки удалена (открытая заявка уходит из реестра только исходом);
//! - объявленный уровень подсистемы в `level!` понижен или запись уровня
//!   удалена (повышение свободно: калитка потребует выполненных требований);
//! - `derived_paths` в `dacc.toml` получил путь, которого не было (различие в
//!   нём больше не обесценивает проверку `review!`, привязанную к дереву);
//! - размеченный блок Upgrade notes в `CHANGELOG.md` был в родителе, а в коммите
//!   его нет (шаг калитки `changelog` судит выпуски не старше самого старого
//!   блока, и снятый блок сужает, что судится; добавить блок свободно).
//!
//! Ужесточение свободно. Ослабляющий коммит несёт трейлер
//! `Dacc-Loosen: <причина>`; без него (или с пустой причиной) — отказ
//! `loosening-unstated`, который называет ручки.
//!
//! Правило одно на оба пути: хук commit-msg сравнивает индекс с HEAD, а
//! `msg-check --range` — каждый коммит диапазона с его родителем. Корневой
//! коммит не ослабляет ничего: сравнивать не с чем. Слияние сравнилось бы с одним из
//! родителей и назвало бы чужие правки, поэтому оно сравнивается с каждым родителем, и
//! судятся только выдачи прав и перенос границы одобренных выдач, расширенные против
//! всех (`grants::introduced`): правка при разрешении слияния. Прочие ручки слияния не судятся, а
//! слияние, равное значению одного из родителей, ничего не вносит: разрешение в сторону,
//! ответвлённую до снятия права или ужесточения границы, возвращает снятое и не судится. Это
//! пробел, который закрывает работа w-merge-loosening трёхсторонним судом слияния.
//!
//! Правило не судит историю задним числом: в диапазоне оно применяется к
//! коммиту, чей Cargo.lock закрепляет dacc-work версии не ниже версии ввода
//! правила, 1.0.0 (`version::LOOSENING_SINCE`: она своя у правила и не растёт с
//! выпусками). Нет Cargo.lock, записи или читаемой версии — правило
//! применяется. Коммит, который создаётся, судится без условий.

mod admission;
mod changelog;
mod cutoff;
mod debt_capacity;
mod derived_paths;
mod grants;
mod intake;
mod level;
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
use std::path::Path;
use std::process::Command;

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
    let knobs = match parent_of(dir, tree) {
        Some(parent) => knobs(dir, tree, &parent, config)?,
        // Индекс без HEAD: сравнивать не с чем. Ревизия — корень или слияние: выдачи слияния.
        None if tree.is_empty() => return Ok(None),
        None => merge_knobs(dir, tree, config)?,
    };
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

/// Ручки, которые коммит ослабляет относительно первого родителя; приземление
/// работы (`work land`) сверяет их с правом loosen профиля. Пусто — коммит
/// ничего не ослабляет или сравнивать не с чем (корневой коммит). Слияние сравнивается с
/// каждым родителем, и его ручки — выдачи прав и перенос границы одобренных выдач,
/// расширенные против всех ([`grants::introduced`], те же, по которым `unlanded_grant` требует
/// приземления слияния); прочие ручки слияния не судятся. Дерево коммита читается вместе с
/// его настройкой.
pub fn commit_knobs(dir: &Path, commit: &str) -> Result<Vec<String>, String> {
    let Some(parent) = parent_of(dir, commit) else {
        if git::parents(dir, commit).len() < 2 {
            return Ok(Vec::new());
        }
        return merge_knobs(dir, commit, &Config::read_tree(dir, commit)?);
    };
    let config = Config::read_tree(dir, commit)?;
    knobs(dir, commit, &parent, &config)
}

/// Ручки слияния (или корня): выдачи прав и перенос границы, расширенные против всех родителей.
fn merge_knobs(dir: &Path, commit: &str, config: &Config) -> Result<Vec<String>, String> {
    let knobs = grants::introduced(dir, commit, config)?;
    Ok(knobs.iter().map(grants::Knob::text).collect())
}

/// Ревизия родителя; `None` — сравнивать не с чем: нет родителя или коммит —
/// слияние.
fn parent_of(dir: &Path, tree: &str) -> Option<String> {
    let parent = if tree.is_empty() {
        "HEAD".to_owned()
    } else {
        format!("{tree}^")
    };
    let exists = |rev: &str| git::succeeds(dir, &["rev-parse", "--verify", "-q", rev]);
    if !exists(&format!("{parent}^{{commit}}")) {
        return None;
    }
    if !tree.is_empty() && exists(&format!("{tree}^2^{{commit}}")) {
        return None;
    }
    Some(parent)
}

/// Сторона сравнения: дерево коммита (или индекс) и дерево родителя.
struct Sides<'a> {
    dir: &'a Path,
    /// Спецификация дерева коммита: пустая строка — индекс.
    now: &'a str,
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

/// Все ослабленные ручки коммита, названные человеку.
fn knobs(dir: &Path, tree: &str, parent: &str, config: &Config) -> Result<Vec<String>, String> {
    let sides = Sides {
        dir,
        now: tree,
        parent,
    };
    let changed = changed_paths(dir, tree)?;
    let mut out = Vec::new();
    for path in &changed {
        if path == RULES_FILE {
            out.extend(rules_knobs(&sides, path)?);
        } else if path.rsplit('/').next() == Some(ALLOW_FILE) {
            out.extend(allow_knobs(&sides, path)?);
        }
    }
    out.extend(component_knobs(&sides, config, &changed));
    out.extend(call_knobs(&sides, config, &changed));
    out.extend(
        admission::knobs(&sides, config, &changed)
            .iter()
            .map(admission::Grant::text),
    );
    out.extend(intake::knobs(&sides, config, &changed));
    out.extend(level::knobs(&sides, config, &changed));
    out.extend(changelog::knobs(&sides, &changed));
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
        out.extend(debt_capacity::knobs(&old, config));
        out.extend(derived_paths::knobs(&old, config));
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

/// Пути, которые меняет коммит: для индекса — против HEAD, для коммита — против
/// родителя (корня и слияния здесь нет: их отсёк `parent_of`).
fn changed_paths(dir: &Path, tree: &str) -> Result<Vec<String>, String> {
    let mut cmd = git::command(dir);
    if tree.is_empty() {
        cmd.args(["diff", "--cached", "--name-only", "--no-renames", "-z"]);
    } else {
        cmd.args([
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "--no-renames",
            "-r",
            "-z",
            tree,
        ]);
    }
    names(cmd, if tree.is_empty() { "the index" } else { tree })
}

/// Имена путей из вывода `git … -z`; `what` называет сравнение в тексте отказа.
fn names(mut cmd: Command, what: &str) -> Result<Vec<String>, String> {
    let out = cmd
        .output()
        .map_err(|error| format!("git did not start: {error}"))?;
    if !out.status.success() {
        return Err(format!("changed paths of {what} cannot be read"));
    }
    Ok(out
        .stdout
        .split(|&byte| byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect())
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
