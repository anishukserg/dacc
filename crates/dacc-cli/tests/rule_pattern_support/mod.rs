//! Общие суждения файлов `rule_pattern_*` (alternation, gap, literal): обе записи правила дают одну
//! проекцию, и чистый файл проходит правило. Обвязку репозитория (`repo`, `emit`, `committed`) файлы
//! держат у себя: её сведение — отдельная работа.

use crate::common::TempRepo;

/// Обе записи дают одну проекцию: порождение обоих репозиториев удаётся, и `dacc.rules` каждого
/// оканчивается строкой `want`.
pub(crate) fn same_projection(repos: &[&TempRepo], want: &str) {
    for repo in repos {
        for target in ["workspace", "rules"] {
            let run = repo.tool(&["emit", target]);
            assert_eq!(run.code, 0, "{}", run.output());
        }
    }
    for repo in repos {
        let projection = std::fs::read_to_string(repo.path("dacc.rules")).unwrap_or_default();
        assert!(projection.ends_with(want), "{projection}");
    }
}

/// Контроль: команда `rules` на закоммиченном репозитории без нарушений отвечает `RULES OK`.
pub(crate) fn clean_file_passes(repo: &TempRepo) {
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 0, "{}", rules.output());
    assert!(
        rules.verdict().starts_with("RULES OK"),
        "{}",
        rules.output()
    );
}
