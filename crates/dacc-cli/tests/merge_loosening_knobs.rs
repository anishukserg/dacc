//! Остальные ручки перечня, которые слияние возвращает (работа w-merge-loosening): значение,
//! ужесточённое на основной ветви и возвращённое слиянием, разрешённым в сторону, ответвлённую до
//! ужесточения, — ручка слияния, как у обычного коммита: порождённые пути (`derived_paths`), вызов
//! `check_crate!(` в корне члена (корень называет снимок рабочего пространства, и слияние,
//! которое трогает только его, всё равно судится), компонент, переведённый на `Exempt`, блок
//! Upgrade notes в `CHANGELOG.md`, объявленный уровень подсистемы. Слияние без правки при
//! разрешении ручки не даёт. Таблица ручек, которые судит `merge_loosening`: пол атак, ёмкость
//! долга, правила, долг.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

#[path = "support/merge.rs"]
mod merge;
use common::TempRepo;
use merge::*;

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";
const EXEMPT: &str =
    "RulesEntry::Exempt {\n        reason: NonEmptyStr::new(\"not wired yet\"),\n    }";
const WITH_CALL: &str = "//! Член.\ndacc::check_crate!();\n";
const WITHOUT_CALL: &str = "//! Член.\n";
const FLOOR: &str = "doctest_floor = \"47\"\n";

fn component(member: &str, rules: &str) -> String {
    format!(
        "dacc_work::component!(\"c-{member}\",\n    member: crate::workspace::{member},\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: {rules},\n);\n"
    )
}

fn level(level: &str) -> String {
    format!(
        "dacc_work::level!(\"level-cli\",\n    subsystem: taxon!(Subsystem, Cli),\n    level: Level::{level},\n);\n"
    )
}

fn changelog(with_new: bool) -> String {
    let new = if with_new {
        "<!-- dacc:upgrade-notes 1.1.0 -->\n- `new`: do\n<!-- /dacc:upgrade-notes -->\n\n"
    } else {
        ""
    };
    format!("# Changelog\n\n{new}<!-- dacc:upgrade-notes 1.0.0 -->\n- `old`: do\n<!-- /dacc:upgrade-notes -->\n")
}

/// Основа: члены `a` (с вызовом) и `b` (без), снимок рабочего пространства, компоненты, уровень L2,
/// журнал изменений с одним блоком и хук commit-msg.
fn base(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", FLOOR);
    repo.write("CHANGELOG.md", &changelog(false));
    repo.write("crates/a/src/lib.rs", WITH_CALL);
    repo.write("crates/b/src/lib.rs", WITHOUT_CALL);
    repo.write(
        "doc/workspace.tsv",
        "# порождено cargo dacc emit workspace — не править\na\tcrates/a\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\nb\tcrates/b\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n",
    );
    repo.write("doc/component/c-a.rs", &component("a", "RulesEntry::Macro"));
    repo.write("doc/component/c-b.rs", &component("b", EXEMPT));
    repo.write("doc/level/level-cli.rs", &level("L2"));
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

/// Ручка: файл, исходный текст (его пишет коммит с причиной), ужесточённый текст и то, что названо.
struct Case {
    name: &'static str,
    path: &'static str,
    from: String,
    tight: String,
    knob: &'static str,
}

#[test]
fn a_merge_that_brings_back_a_tightened_value_is_judged_for_the_other_knobs() {
    let cases = [
        Case {
            name: "derived",
            path: "dacc.toml",
            from: format!("{FLOOR}derived_paths = \"site/src\"\n"),
            tight: FLOOR.to_owned(),
            knob: "derived_paths widened: site/src",
        },
        Case {
            name: "check-crate",
            path: "crates/b/src/lib.rs",
            from: WITHOUT_CALL.to_owned(),
            tight: WITH_CALL.to_owned(),
            knob: "check_crate!( removed: crates/b/src/lib.rs (member b)",
        },
        Case {
            name: "component",
            path: "doc/component/c-b.rs",
            from: component("b", EXEMPT),
            tight: component("b", "RulesEntry::Macro"),
            knob: "component exempted: doc/component/c-b.rs (member b)",
        },
        Case {
            name: "changelog",
            path: "CHANGELOG.md",
            from: changelog(false),
            tight: changelog(true),
            knob: "changelog block removed (1.1.0)",
        },
        Case {
            name: "level",
            path: "doc/level/level-cli.rs",
            from: level("L2"),
            tight: level("L3"),
            knob: "level cli: lowered (L3 → L2)",
        },
    ];
    for case in cases {
        for back in [true, false] {
            let repo = base(&format!("mlk-{}-{back}", case.name));
            repo.write(case.path, &case.from);
            commit(&repo, "[CHORE](cli): исходное", REASON);
            let start = head(&repo);
            let main = branch(&repo);
            repo.git(&["checkout", "-q", "-b", "side"]);
            repo.write("side.txt", "сторона\n");
            commit(&repo, "[CHORE](cli): сторона", "");
            repo.git(&["checkout", "-q", &main]);
            repo.write(case.path, &case.tight);
            commit(&repo, "[CHORE](cli): ужесточение", "");
            repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
            if back {
                repo.git(&["checkout", "side", "--", case.path]);
            }
            conclude(&repo, "");
            let run = range(&repo, &start);
            if back {
                assert_unstated(&run, case.knob);
                state_reason(&repo);
                let run = range(&repo, &start);
                assert_eq!(run.code, 0, "{}: {}", case.name, run.output());
            } else {
                assert_eq!(run.code, 0, "{} без правки: {}", case.name, run.output());
            }
        }
    }
}

/// Файл правил качества (работа w-rules-protection): стороны правят разные защищённые файлы с
/// причиной, слияние без правки при разрешении ничего не даёт; конфликт в одном файле, разрешённый
/// строкой, которой нет у родителя, — ручка слияния.
#[test]
fn a_merge_that_resolves_a_conflict_in_a_quality_file_is_judged() {
    for conflict in [false, true] {
        let repo = base(&format!("mlk-quality-{conflict}"));
        repo.write("clippy.toml", "a = 1\n");
        repo.write("deny.toml", "a = 1\n");
        commit(&repo, "[CHORE](cli): исходное", REASON);
        let start = head(&repo);
        let main = branch(&repo);
        repo.git(&["checkout", "-q", "-b", "side"]);
        repo.write("clippy.toml", "a = 2\n");
        commit(&repo, "[CHORE](cli): сторона", REASON);
        repo.git(&["checkout", "-q", &main]);
        let (path, text) = if conflict {
            ("clippy.toml", "a = 3\n")
        } else {
            ("deny.toml", "a = 3\n")
        };
        repo.write(path, text);
        commit(&repo, "[CHORE](cli): основная", REASON);
        let merged = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
        assert_eq!(merged, i32::from(conflict));
        if conflict {
            repo.write("clippy.toml", "a = 4\n");
        }
        conclude(&repo, "");
        let run = range(&repo, &start);
        if conflict {
            assert_unstated(&run, "quality file changed: clippy.toml");
            state_reason(&repo);
            let run = range(&repo, &start);
            assert_eq!(run.code, 0, "{}", run.output());
        } else {
            assert_eq!(run.code, 0, "{}", run.output());
        }
    }
}
