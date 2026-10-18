//! Правило с областью или членами, которые не выбирают ни одного файла ни в одном члене (работы
//! w-rule-forbidden-pattern и w-rule-scope, ADR-2026-068).
//!
//! `check_crate` отказывает крейту без файлов, потому что пустая проверка не бывает зелёной. Правило
//! с областью или членами пусто так же, но видно это только по всему рабочему пространству: в одном
//! крейте область законно ничего не выбирает (правило пишут для всех членов, а нужный каталог есть у
//! одного), а правило с членами в остальных членах не действует вовсе. Макрос видит один крейт,
//! поэтому судит калитка: она складывает число сканируемых файлов каждого правила по членам, и ноль
//! в сумме — отказ с собственным кодом. Опечатка в области или в имени члена без этого молча
//! выключала бы правило; члены и область берутся вместе: правило с членом `beta` и областью, что
//! есть только у `alpha`, не выбирает ничего.

use dacc_rules::Rule;
use std::collections::BTreeMap;

/// Правило, чьи члены и область ничего не выбирают во всём рабочем пространстве.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EmptyScope {
    /// Идентификатор правила.
    rule: String,
    /// Охват словами: «the scope `a`, `b`», «the members `x`» или оба, как они записаны в правиле.
    what: String,
    /// Правило называет члены: исправление называет и их.
    members: bool,
}

impl EmptyScope {
    /// Строка перечня нарушений: правило, охват и действие.
    pub(super) fn line(&self) -> String {
        let action = if self.members {
            "correct the members or the scope, or remove the rule"
        } else {
            "correct the scope or remove the rule"
        };
        format!(
            "{}: {} matches no file the rule scans in any member — {action}",
            self.rule, self.what
        )
    }

    /// Текст отказа калитки, когда это единственное нарушение: из него подсказка берёт правило и
    /// охват (`hint::rule_scope_empty`).
    pub(super) fn reason(&self) -> String {
        format!(
            "rules: {} of the rule {} matches no file the rule scans in any member",
            self.what, self.rule
        )
    }
}

/// Имена или шаблоны в обратных кавычках через запятую, как они записаны в правиле.
fn shown<S: AsRef<str>>(items: &[S]) -> String {
    let quoted: Vec<String> = items
        .iter()
        .map(|item| format!("`{}`", item.as_ref()))
        .collect();
    quoted.join(", ")
}

/// Правила с областью или членами, у которых сумма сканируемых файлов по всем членам равна нулю.
/// `scanned` — число файлов каждого правила в каждом члене, сложенное по членам; правило, которого
/// в счёте нет (членов нет вовсе), считается пустым. Порядок — порядок правил.
pub(super) fn empty_scopes(rules: &[Rule], scanned: &BTreeMap<String, usize>) -> Vec<EmptyScope> {
    rules
        .iter()
        .filter_map(|rule| {
            if scanned.get(&rule.id).copied().unwrap_or(0) > 0 {
                return None;
            }
            let members =
                (!rule.members.is_empty()).then(|| format!("the members {}", shown(&rule.members)));
            let scope = rule
                .scope_globs()
                .map(|globs| format!("the scope {}", shown(&globs)));
            let what = match (&members, scope) {
                (Some(members), Some(scope)) => format!("{members} and {scope}"),
                (Some(members), None) => members.clone(),
                (None, Some(scope)) => scope,
                (None, None) => return None,
            };
            Some(EmptyScope {
                rule: rule.id.clone(),
                what,
                members: members.is_some(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dacc_rules::MeasureBuf;

    fn pattern_rule(id: &str, scope: &[&str]) -> Rule {
        Rule::new(
            id,
            MeasureBuf::ForbiddenPattern {
                pattern: "Rc".to_owned(),
                scope: scope.iter().map(|g| (*g).to_owned()).collect(),
                production_only: true,
            },
        )
    }

    fn marker_rule(id: &str, scope: &[&str]) -> Rule {
        Rule::new(
            id,
            MeasureBuf::MarkerNear {
                pattern: "unsafe {".to_owned(),
                marker: "SAFETY:".to_owned(),
                window: 2,
                scope: scope.iter().map(|g| (*g).to_owned()).collect(),
                production_only: true,
            },
        )
    }

    fn inventory_rule(id: &str, scope: &[&str], mode: &str) -> Rule {
        Rule::new(
            id,
            MeasureBuf::PatternInventory {
                pattern: "unsafe {".to_owned(),
                scope: scope.iter().map(|g| (*g).to_owned()).collect(),
                production_only: true,
                mode: mode.to_owned(),
            },
        )
    }

    fn size_rule() -> Rule {
        Rule::new(
            "r-size",
            MeasureBuf::FileLines {
                limit: 5,
                test_limit: 5,
            },
        )
    }

    /// Пусто только правило с областью, у которого в сумме ноль; мера без области в счёт не идёт.
    #[test]
    fn only_a_scoped_rule_with_a_zero_total_is_empty() {
        let rules = [
            pattern_rule("r-live", &["src/**"]),
            pattern_rule("r-typo", &["src/qeury/**", "!src/gen/**"]),
            pattern_rule("r-absent", &["src/**"]),
            size_rule(),
            marker_rule("r-marker-live", &["src/**"]),
            marker_rule("r-marker-typo", &["src/ffi/**", "!src/ffi/gen/**"]),
            inventory_rule("r-inv-live", &["src/**"], "exact"),
            inventory_rule("r-inv-typo", &["src/unsafe_/**"], "exact"),
            inventory_rule("r-inv-down-typo", &["src/unsafe_/**"], "ratchet-down"),
        ];
        let scanned = BTreeMap::from([
            ("r-live".to_owned(), 2),
            ("r-typo".to_owned(), 0),
            ("r-size".to_owned(), 0),
            ("r-marker-live".to_owned(), 1),
            ("r-marker-typo".to_owned(), 0),
            ("r-inv-live".to_owned(), 4),
            ("r-inv-typo".to_owned(), 0),
            ("r-inv-down-typo".to_owned(), 0),
        ]);
        let empty = empty_scopes(&rules, &scanned);
        let names: Vec<&str> = empty.iter().map(|e| e.rule.as_str()).collect();
        assert_eq!(
            names,
            [
                "r-typo",
                "r-absent",
                "r-marker-typo",
                "r-inv-typo",
                "r-inv-down-typo"
            ]
        );
        assert_eq!(
            empty[3].line(),
            "r-inv-typo: the scope `src/unsafe_/**` matches no file the rule scans in any member — correct the scope or remove the rule"
        );
        assert_eq!(
            empty[0].line(),
            "r-typo: the scope `src/qeury/**`, `!src/gen/**` matches no file the rule scans in any member — correct the scope or remove the rule"
        );
        assert_eq!(
            empty[0].reason(),
            "rules: the scope `src/qeury/**`, `!src/gen/**` of the rule r-typo matches no file the rule scans in any member"
        );
        // Правило с пометкой называет область тем же текстом.
        assert_eq!(
            empty[2].line(),
            "r-marker-typo: the scope `src/ffi/**`, `!src/ffi/gen/**` matches no file the rule scans in any member — correct the scope or remove the rule"
        );
    }

    fn file_rule(id: &str) -> Rule {
        Rule::new(
            id,
            MeasureBuf::FileLines {
                limit: 5,
                test_limit: 5,
            },
        )
    }

    /// Члены входят в счёт вместе с областью: правило с членами пусто, когда ни в одном названном
    /// члене нет файла; охват называет члены, область или оба. Правило без членов и области — мера
    /// всех файлов — в счёт не идёт, а правило с членами и живым счётом пустым не считается.
    #[test]
    fn members_count_with_the_scope_and_are_named_in_the_refusal() {
        let rules = [
            file_rule("r-members").with_members(&["alpha", "beta"]),
            file_rule("r-both")
                .with_members(&["beta"])
                .with_scope(&["src/query/**"]),
            file_rule("r-scope").with_scope(&["src/query/**"]),
            file_rule("r-live").with_members(&["alpha"]),
            file_rule("r-plain"),
        ];
        let scanned = BTreeMap::from([
            ("r-members".to_owned(), 0),
            ("r-both".to_owned(), 0),
            ("r-scope".to_owned(), 0),
            ("r-live".to_owned(), 7),
        ]);
        let empty = empty_scopes(&rules, &scanned);
        let lines: Vec<String> = empty.iter().map(EmptyScope::line).collect();
        assert_eq!(
            lines,
            [
                "r-members: the members `alpha`, `beta` matches no file the rule scans in any member — correct the members or the scope, or remove the rule",
                "r-both: the members `beta` and the scope `src/query/**` matches no file the rule scans in any member — correct the members or the scope, or remove the rule",
                "r-scope: the scope `src/query/**` matches no file the rule scans in any member — correct the scope or remove the rule",
            ]
        );
        assert_eq!(
            empty[1].reason(),
            "rules: the members `beta` and the scope `src/query/**` of the rule r-both matches no file the rule scans in any member"
        );
    }
}
