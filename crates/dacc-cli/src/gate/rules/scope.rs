//! Правило с областью, которая не выбирает ни одного файла ни в одном члене (работа
//! w-rule-forbidden-pattern, ADR-2026-068).
//!
//! `check_crate` отказывает крейту без файлов, потому что пустая проверка не бывает зелёной. Правило
//! с областью пусто так же, но видно это только по всему рабочему пространству: в одном крейте
//! область законно ничего не выбирает (правило пишут для всех членов, а нужный каталог есть у
//! одного). Макрос видит один крейт, поэтому судит калитка: она складывает число сканируемых
//! файлов каждого правила по членам, и ноль в сумме — отказ с собственным кодом. Опечатка в
//! области без этого молча выключала бы правило.

use dacc_rules::Rule;
use std::collections::BTreeMap;

/// Правило, чья область ничего не выбирает во всём рабочем пространстве.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EmptyScope {
    /// Идентификатор правила.
    rule: String,
    /// Шаблоны области в обратных кавычках через запятую, как они записаны в мере.
    scope: String,
}

impl EmptyScope {
    /// Строка перечня нарушений: правило, область и действие.
    pub(super) fn line(&self) -> String {
        format!(
            "{}: the scope {} matches no file the rule scans in any member — correct the scope or remove the rule",
            self.rule, self.scope
        )
    }

    /// Текст отказа калитки, когда это единственное нарушение: из него подсказка берёт правило и
    /// область (`hint::rule_scope_empty`).
    pub(super) fn reason(&self) -> String {
        format!(
            "rules: the scope {} of the rule {} matches no file the rule scans in any member",
            self.scope, self.rule
        )
    }
}

/// Правила с областью, у которых сумма сканируемых файлов по всем членам равна нулю. `scanned` —
/// число файлов каждого правила в каждом члене, сложенное по членам; правило, которого в счёте
/// нет (членов нет вовсе), считается пустым. Порядок — порядок правил.
pub(super) fn empty_scopes(rules: &[Rule], scanned: &BTreeMap<String, usize>) -> Vec<EmptyScope> {
    rules
        .iter()
        .filter_map(|rule| {
            let globs = rule.measure.scope()?;
            if scanned.get(&rule.id).copied().unwrap_or(0) > 0 {
                return None;
            }
            let shown: Vec<String> = globs.iter().map(|glob| format!("`{glob}`")).collect();
            Some(EmptyScope {
                rule: rule.id.clone(),
                scope: shown.join(", "),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dacc_rules::MeasureBuf;

    fn pattern_rule(id: &str, scope: &[&str]) -> Rule {
        Rule {
            id: id.to_owned(),
            measure: MeasureBuf::ForbiddenPattern {
                pattern: "Rc".to_owned(),
                scope: scope.iter().map(|g| (*g).to_owned()).collect(),
                production_only: true,
            },
        }
    }

    fn marker_rule(id: &str, scope: &[&str]) -> Rule {
        Rule {
            id: id.to_owned(),
            measure: MeasureBuf::MarkerNear {
                pattern: "unsafe {".to_owned(),
                marker: "SAFETY:".to_owned(),
                window: 2,
                scope: scope.iter().map(|g| (*g).to_owned()).collect(),
                production_only: true,
            },
        }
    }

    fn inventory_rule(id: &str, scope: &[&str], mode: &str) -> Rule {
        Rule {
            id: id.to_owned(),
            measure: MeasureBuf::PatternInventory {
                pattern: "unsafe {".to_owned(),
                scope: scope.iter().map(|g| (*g).to_owned()).collect(),
                production_only: true,
                mode: mode.to_owned(),
            },
        }
    }

    fn size_rule() -> Rule {
        Rule {
            id: "r-size".to_owned(),
            measure: MeasureBuf::FileLines {
                limit: 5,
                test_limit: 5,
            },
        }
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
}
