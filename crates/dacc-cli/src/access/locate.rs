//! Компонент места в коде (работа w-where-by-component, решение 56): член
//! рабочего пространства — по самому длинному префиксу каталога из снимка
//! `doc/workspace.tsv`, компонент — запись `component!`, чей `member` называет
//! этого члена. Факты берутся из реестра, а не из документов, цитирующих
//! якоря: файл без якоря тоже получает подсистему и владельца.

use super::form::subsystems_in;
use super::records;
use crate::config::Config;
use crate::record;
use std::path::Path;

/// Ответ о члене, когда снимка рабочего пространства нет.
const NO_SNAPSHOT: &str = "unknown (no workspace snapshot)";
/// Ответ о члене, когда файл лежит вне каталогов членов.
const NO_MEMBER: &str = "no member";
/// Ответ о компоненте, когда записи у члена нет.
const NO_COMPONENT: &str = "none (no component record)";

/// Факты о месте из реестра: ничего не пусто, неизвестность названа словами.
pub(super) struct Locus {
    pub member: String,
    pub component: String,
    /// Подсистема компонента — первая в перечне подсистем места.
    pub subsystem: Option<String>,
    pub owner: String,
    pub rules: String,
}

impl Locus {
    /// Подсистема компонента — первая в перечне, без повторов.
    pub(super) fn lead(&self, subsystems: &mut Vec<String>) {
        if let Some(own) = &self.subsystem {
            subsystems.retain(|sub| sub != own);
            subsystems.insert(0, own.clone());
        }
    }

    fn of_member(member: &str, component: &str, owner: &str, rules: &str) -> Locus {
        Locus {
            member: member.to_owned(),
            component: component.to_owned(),
            subsystem: None,
            owner: owner.to_owned(),
            rules: rules.to_owned(),
        }
    }
}

/// Член снимка: имя пакета и каталог от корня дерева.
pub(crate) struct Member {
    pub(crate) name: String,
    pub(crate) dir: String,
}

/// Члены из снимка; `None` — снимка нет или он нечитаем. Единственное чтение `workspace.tsv` для
/// мест кода и для шага калитки `cycles` (`gate::baseline_cycles`).
pub(crate) fn members(tree: &Path, config: &Config) -> Option<Vec<Member>> {
    let text = std::fs::read_to_string(crate::workspace::path(tree, config)).ok()?;
    Some(
        text.lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
            .filter_map(|line| {
                let mut cells = line.split('\t');
                let name = cells.next()?.to_owned();
                let dir = cells.next()?.to_owned();
                Some(Member { name, dir })
            })
            .collect(),
    )
}

/// Имя пакета члена по идентификатору из записи компонента
/// (`crate::workspace::dacc_cli` — `dacc_cli`): имя берётся из снимка, потому
/// что дефис и подчёркивание в идентификаторе не различаются. Нет снимка или
/// члена в нём — `None`.
pub(super) fn member_name(tree: &Path, config: &Config, ident: &str) -> Option<String> {
    members(tree, config)?
        .into_iter()
        .map(|member| member.name)
        .find(|name| name.replace('-', "_") == ident)
}

/// Каталоги членов рабочего пространства от корня дерева; пусто, когда снимка
/// нет. Корневой крейт (`.`) представлен своим `src`: корень дерева содержит и
/// чужие каталоги.
pub(super) fn member_dirs(tree: &Path, config: &Config) -> Vec<String> {
    members(tree, config)
        .unwrap_or_default()
        .into_iter()
        .map(|member| {
            if member.dir == "." {
                "src".to_owned()
            } else {
                member.dir
            }
        })
        .collect()
}

/// Член файла: каталог с самым длинным префиксом (`.` — корень дерева).
fn member_of<'a>(members: &'a [Member], file: &str) -> Option<&'a Member> {
    let file = file.trim_start_matches("./");
    members
        .iter()
        .filter(|member| {
            member.dir == "."
                || file
                    .strip_prefix(member.dir.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
        })
        .max_by_key(|member| {
            if member.dir == "." {
                0
            } else {
                member.dir.len()
            }
        })
}

/// Имя из `taxon!(<kind>, X)`.
pub(super) fn taxon_name(value: &str, kind: &str) -> Option<String> {
    let marker = format!("taxon!({kind}, ");
    let after = &value[value.find(&marker)? + marker.len()..];
    let name = after[..after.find(')')?].trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Вход правил, который не разобрать.
const UNREADABLE_RULES: &str = "unknown (unreadable rules entry)";

/// Вход правил компонента: `macro` или `exempt (причина)`. Читает по вхождению слова, а не по
/// разбору [`record::entry_form`]: форма, которую калитка отвергает, остаётся названной по слову.
pub(super) fn rules_entry(value: &str) -> String {
    let flat = record::flat(value);
    if flat.contains("Exempt") {
        match record::string_literal(value) {
            Some(reason) => format!("exempt ({reason})"),
            None => "exempt".to_owned(),
        }
    } else if flat.contains("Macro") {
        "macro".to_owned()
    } else {
        UNREADABLE_RULES.to_owned()
    }
}

/// Факты о файле: член по снимку, компонент по записям `doc/component`.
pub(super) fn locate(tree: &Path, config: &Config, file: &str) -> Locus {
    let Some(members) = members(tree, config) else {
        return Locus::of_member(NO_SNAPSHOT, NO_SNAPSHOT, NO_SNAPSHOT, NO_SNAPSHOT);
    };
    let Some(member) = member_of(&members, file) else {
        return Locus::of_member(NO_MEMBER, "none", "none", "none");
    };
    let ident = member.name.replace('-', "_");
    for (id, text) in records(&tree.join(&config.doc).join("component")) {
        let fields = record::record_fields(&text);
        let named = record::field_value(&fields, "member").and_then(record::last_ident);
        if named.as_deref() != Some(ident.as_str()) {
            continue;
        }
        let subsystem = record::field_value(&fields, "subsystem")
            .and_then(|value| subsystems_in(value).into_iter().next());
        let owner = record::field_value(&fields, "owner")
            .and_then(|value| taxon_name(value, "Team"))
            .unwrap_or_else(|| "unknown (unreadable owner)".to_owned());
        let rules = record::field_value(&fields, "rules")
            .map_or_else(|| UNREADABLE_RULES.to_owned(), rules_entry);
        let mut locus = Locus::of_member(&member.name, &id, &owner, &rules);
        locus.subsystem = subsystem;
        return locus;
    }
    Locus::of_member(&member.name, NO_COMPONENT, NO_COMPONENT, NO_COMPONENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Entry;

    fn member(name: &str, dir: &str) -> Member {
        Member {
            name: name.to_owned(),
            dir: dir.to_owned(),
        }
    }

    /// Побеждает самый длинный префикс; соседний каталог с общим началом имени
    /// не член.
    #[test]
    fn longest_member_directory_wins() {
        let all = vec![
            member("root", "."),
            member("a", "crates/a"),
            member("ab", "crates/a/nested"),
        ];
        assert_eq!(member_of(&all, "crates/a/src/x.rs").unwrap().name, "a");
        assert_eq!(member_of(&all, "crates/a/nested/x.rs").unwrap().name, "ab");
        assert_eq!(member_of(&all, "crates/ab/x.rs").unwrap().name, "root");
        let none = vec![member("a", "crates/a")];
        assert!(member_of(&none, "crates/ab/x.rs").is_none());
    }

    /// Одна запись входа правил читается одинаково везде, где её читают: калитка (`gate::rules`),
    /// ручка ослабления (`loosening`) и `locate`. Калитка принимает только запись, сырое значение
    /// которой начинается с `RulesEntry::Macro` или `RulesEntry::Exempt`: запись с путём, с пробелом
    /// или переводом строки внутри имени она отвергает, а ручка читает любую форму. `locate` по-
    /// прежнему называет вариант по слову, и на отвергнутых формах его ответ тот же, что был.
    #[test]
    fn every_reader_of_a_rules_entry_agrees_on_every_form() {
        const EXEMPT: &str = "Exempt { reason: NonEmptyStr::new(\"r\") }";
        let unknown = "unknown (unreadable rules entry)";
        // (поле `rules`; ручка ослабления; калитка; ответ locate)
        let forms = [
            (
                "RulesEntry::Macro".to_owned(),
                Some(Entry::Macro),
                Some(Entry::Macro),
                "macro",
            ),
            (
                "dacc::RulesEntry::Macro".to_owned(),
                Some(Entry::Macro),
                None,
                "macro",
            ),
            (
                format!("RulesEntry::{EXEMPT}"),
                Some(Entry::Exempt),
                Some(Entry::Exempt),
                "exempt (r)",
            ),
            (
                format!("dacc::RulesEntry::{EXEMPT}"),
                Some(Entry::Exempt),
                None,
                "exempt (r)",
            ),
            (
                "RulesEntry:: Macro".to_owned(),
                Some(Entry::Macro),
                None,
                "macro",
            ),
            (
                format!("RulesEntry::\n    {EXEMPT}"),
                Some(Entry::Exempt),
                None,
                "exempt (r)",
            ),
            ("RulesEntry::MacroX".to_owned(), None, None, "macro"),
            (EXEMPT.to_owned(), None, None, "exempt (r)"),
            ("RulesEntry::Other".to_owned(), None, None, unknown),
        ];
        for (rules, loosened, gated, shown) in forms {
            let text =
                format!("component!(\"c-a\",\n member: crate::workspace::a,\n rules: {rules},\n);");
            let loosening = crate::loosening::entry_of(&text).map(|(_, entry)| entry);
            assert_eq!(loosening, loosened, "loosening: {rules}");
            assert_eq!(
                crate::gate::rules::bare_entry_of(&rules),
                gated,
                "gate: {rules}"
            );
            assert_eq!(rules_entry(&rules), shown, "locate: {rules}");
        }
    }

    #[test]
    fn rules_entry_reads_both_variants() {
        assert_eq!(rules_entry("RulesEntry::Macro"), "macro");
        assert_eq!(
            rules_entry("RulesEntry::Exempt { reason: NonEmptyStr::new(\"later\") }"),
            "exempt (later)"
        );
    }
}
