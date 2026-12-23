//! Пол числа тестов как ручка ослабления (ADR-2026-061, работа w-gate-tests-floor): ввод ключа
//! `tests_floor` и подъём пола ужесточают, снижение и снятие ослабляют и требуют трейлер
//! `Dacc-Loosen`: пол ниже или без пола возвращает раннеру дерева, не запускающему тесты, простор.
//!
//! Там же — ручки 1.2 в целом не судят историю задним числом (ADR-2026-061, работа
//! w-loosening-knob-since): коммит диапазона, чей Cargo.lock закрепляет dacc-work ниже 1.2.0, сделан
//! до этих ручек (долг линтов, файлы правил качества, добавочные шаги, `tests_floor`,
//! `harness_false_targets`, `commit_test_profile`) и ими не судится; закрепление 1.2.0 — судится.
//! Ручки 1.0 и 1.1 судят по-прежнему, коммит, который создаётся, — без условий.

use crate::common::{Run, TempRepo};
use crate::loosening_base::{toml_loosens, toml_tightens, toml_with, tree, FLOOR, LOCK};

fn toml(floor: Option<usize>) -> String {
    toml_with("tests_floor", floor.map(|n| n.to_string()).as_deref())
}

#[test]
fn lowering_or_removing_the_tests_floor_is_a_loosening() {
    toml_loosens(
        "tfloor-lower",
        &toml(Some(900)),
        &toml(Some(800)),
        "tests_floor lowered (900 → 800)",
    );
    toml_loosens(
        "tfloor-remove",
        &toml(Some(900)),
        &toml(None),
        "tests_floor removed (900 → none)",
    );
}

#[test]
fn entering_and_raising_the_tests_floor_are_free() {
    toml_tightens("tfloor-enter", &toml(None), &toml(Some(900)));
    toml_tightens("tfloor-raise", &toml(Some(900)), &toml(Some(950)));
}

const ARMED: &str = "[workspace.lints.clippy]\nall = { level = \"deny\", priority = -1 }\n";

/// Корневые исключения линтов в `count` строк.
fn root_attrs(count: usize) -> String {
    let lines: Vec<String> = (0..count)
        .map(|index| format!("#![expect(clippy::lint_{index}, reason = \"причина\")]\n"))
        .collect();
    format!("{}pub fn f() {{}}\n", lines.concat())
}

/// Ослабление: `files` — база (путь, текст), `edits` — правка поверх неё, `knob` — что отказ называет.
struct Case {
    name: &'static str,
    files: Vec<(&'static str, String)>,
    edits: Vec<(&'static str, String)>,
    knob: &'static str,
}

fn keys(extra: &str) -> String {
    format!("{FLOOR}{extra}")
}

/// Ручки, которых в v1.1.0 не было.
fn knobs_of_1_2() -> Vec<Case> {
    vec![
        Case {
            name: "tests-floor",
            files: vec![("dacc.toml", keys("tests_floor = \"900\"\n"))],
            edits: vec![("dacc.toml", keys("tests_floor = \"800\"\n"))],
            knob: "tests_floor lowered (900 → 800)",
        },
        Case {
            name: "harness-false-targets",
            files: vec![("dacc.toml", keys("harness_false_targets = \"bench\"\n"))],
            edits: vec![("dacc.toml", keys("harness_false_targets = \"bench wal\"\n"))],
            knob: "harness_false_targets widened: wal",
        },
        Case {
            name: "commit-test-profile",
            files: vec![("dacc.toml", keys(""))],
            edits: vec![("dacc.toml", keys("commit_test_profile = \"fast\"\n"))],
            knob: "commit_test_profile entered (none → fast)",
        },
        Case {
            name: "extra-step",
            files: vec![("dacc.toml", keys(""))],
            edits: vec![(
                "dacc.toml",
                keys("extra_steps = \"x\"\nstep_x_command = \"true\"\nstep_x_tier = \"commit\"\n"),
            )],
            knob: "extra step `x` added",
        },
        Case {
            name: "quality-file",
            files: vec![
                ("dacc.toml", keys("")),
                ("clippy.toml", "a = 1\n".to_owned()),
            ],
            edits: vec![("clippy.toml", "a = 2\n".to_owned())],
            knob: "quality file changed: clippy.toml",
        },
        Case {
            name: "lint-debt",
            files: vec![
                ("dacc.toml", keys("")),
                ("Cargo.toml", ARMED.to_owned()),
                ("src/lib.rs", root_attrs(1)),
            ],
            edits: vec![("src/lib.rs", root_attrs(2))],
            knob: "root lint attributes grew (1 → 2)",
        },
    ]
}

/// Ручки, которые были в v1.1.0.
fn knobs_of_1_1() -> Vec<Case> {
    vec![
        Case {
            name: "doctest-floor",
            files: vec![("dacc.toml", keys(""))],
            edits: vec![("dacc.toml", "doctest_floor = \"30\"\n".to_owned())],
            knob: "doctest_floor lowered: 47 -> 30",
        },
        Case {
            name: "debt-capacity",
            files: vec![("dacc.toml", keys("debt_capacity = \"5\"\n"))],
            edits: vec![("dacc.toml", keys("debt_capacity = \"8\"\n"))],
            knob: "debt_capacity raised (5 → 8)",
        },
    ]
}

/// Репозиторий с базовым коммитом (закрепление 1.0.0) и правкой `case` без хука; закрепление правки —
/// `pin`. Возвращает репозиторий и базу диапазона.
fn changed(case: &Case, suffix: &str, pin: &str) -> (TempRepo, String) {
    let files: Vec<(&str, &str)> = case.files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let repo = tree(&format!("knob-since-{}-{suffix}", case.name), &files);
    repo.commit_work("[CHORE](cli): база", "w-dec");
    let base = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("Cargo.lock", &LOCK.replace("1.0.0", pin));
    // Инструмент 1.2.0 над деревом, закрепившим 1.1.0: окно перехода между выпусками.
    repo.set_tool_version("1.2.0");
    for (path, text) in &case.edits {
        repo.write(path, text);
    }
    (repo, base)
}

/// Диапазон `base..HEAD` по правке, сделанной мимо хука.
fn range(case: &Case, pin: &str) -> Run {
    let (repo, base) = changed(case, pin, pin);
    repo.commit_work("[FEAT](cli): правка", "w-dec");
    repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")])
}

#[test]
fn a_1_2_knob_does_not_judge_a_commit_pinning_dacc_below_1_2_0() {
    for case in knobs_of_1_2() {
        let run = range(&case, "1.1.0");
        assert_eq!(run.code, 0, "{}: {}", case.name, run.output());
    }
}

/// Каждая ручка `cases` на закреплении `pin` отказывается `loosening-unstated` и называет себя.
fn all_refused(cases: &[Case], pin: &str) {
    for case in cases {
        let run = range(case, pin);
        assert_eq!(run.code, 1, "{}: {}", case.name, run.output());
        let out = run.output();
        assert!(out.contains("loosening-unstated"), "{}: {out}", case.name);
        assert!(out.contains(case.knob), "{}: {out}", case.name);
    }
}

#[test]
fn a_1_2_knob_judges_a_commit_pinning_dacc_1_2_0() {
    all_refused(&knobs_of_1_2(), "1.2.0");
}

#[test]
fn a_1_0_or_1_1_knob_judges_a_commit_pinning_dacc_1_1_0() {
    all_refused(&knobs_of_1_1(), "1.1.0");
}

/// Коммит, который создаётся, судится без условий: закрепление ниже 1.2.0 в индексе ручку не снимает.
#[test]
fn the_commit_being_created_is_judged_whatever_the_lock_pins() {
    for case in knobs_of_1_2() {
        let (repo, _) = changed(&case, "index", "1.1.0");
        repo.git(&["add", "-A"]);
        let file = repo.outside("message.txt", "[FEAT](cli): правка\n\nDacc-Work: w-dec\n");
        let run = repo.tool(&["hook", "commit-msg", &file.to_string_lossy()]);
        assert_eq!(run.code, 1, "{}: {}", case.name, run.output());
        assert!(
            run.output().contains(case.knob),
            "{}: {}",
            case.name,
            run.output()
        );
    }
}
