//! Общее файлов `rule_pattern_*` (alternation, gap, literal, empty): репозиторий с двумя членами и
//! одним правилом, порождение проекций, коммит, суждения «обе записи дают одну проекцию» и «чистый
//! файл проходит правило».

use crate::common::{Run, TempRepo, WITH_CALL};

/// Репозиторий из членов `alpha` и `beta` с вызовом макроса, каталога журнала и команды проекта вместо
/// шагов cargo: сценарии ждут отказ на шаге `rules` либо проход мимо.
pub(crate) fn members_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), WITH_CALL);
    }
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    repo
}

/// `members_repo` с записью правила `doc/rule/<rule>.rs` и файлом `crates/alpha/src/bad.rs`.
pub(crate) fn pattern_repo(name: &str, rule: &str, record_text: &str, bad: &str) -> TempRepo {
    let repo = members_repo(name);
    repo.write("crates/alpha/src/bad.rs", bad);
    repo.write(&format!("doc/rule/{rule}.rs"), record_text);
    repo
}

/// Снимок и проекции в свежем виде; код выхода каждого порождения.
pub(crate) fn emit(repo: &TempRepo) -> Vec<Run> {
    ["workspace", "rules"]
        .iter()
        .map(|target| repo.tool(&["emit", target]))
        .collect()
}

/// Порождение удалось; дерево закоммичено с темой `subject`.
pub(crate) fn committed(repo: &TempRepo, subject: &str) {
    for run in emit(repo) {
        assert_eq!(run.code, 0, "{}", run.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", subject]);
}

/// Обе записи дают одну проекцию: порождение обоих репозиториев удаётся, и `dacc.rules` каждого
/// оканчивается строкой `want`.
pub(crate) fn same_projection(repos: &[&TempRepo], want: &str) {
    for repo in repos {
        for run in emit(repo) {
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
    repo.tool(&["rules"]).assert_rules_ok();
}
