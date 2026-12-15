//! Выбор яруса хуком pre-commit (ADR-2026-077, работа w-gate-records-tier):
//! ярус записей получает только коммит, все пути которого названы списком
//! явно. Список разрешающий: любой другой путь, переименование наружу и
//! снаружи, слияние, первый коммит, проект с `gate_command`, приземление в
//! журнале и флаг `--commit-tier` ведут на обычный ярус коммита.
//!
//! Хук печатает выбор строкой `pre-commit: records tier — …` или
//! `pre-commit: commit tier — <причина>` до первого шага калитки. У пробных
//! репозиториев нет `Cargo.toml`, и калитка отказывает сразу после дешёвых
//! шагов, не запуская cargo: сценарии судят выбор, а не прогон.
#![expect(
    clippy::semicolon_if_nothing_returned,
    reason = "LINT-DEBT: 6 мест на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 16 мест на 2026-12-15")]

mod common;

use common::tier::{
    attempt, chosen, hooked, hooked_empty, remove, rename, try_change, try_change_env, LANDED,
    STARTED,
};
use common::TempRepo;

/// Каталоги записей реестра из решения 1.
const RECORD_DIRS: [&str; 11] = [
    "adr",
    "rfc",
    "thrust",
    "slice",
    "work",
    "review",
    "limitation",
    "obligation",
    "upgrade",
    "intake",
    "invariant",
];

fn records(output: &str) -> bool {
    chosen(output).starts_with("pre-commit: records tier")
}

fn commit_tier(output: &str) -> bool {
    chosen(output).starts_with("pre-commit: commit tier")
}

#[test]
fn each_record_directory_of_the_list_is_the_records_tier() {
    let repo = hooked("tier-dirs", &[("README.md", "база\n")]);
    for dir in RECORD_DIRS {
        let output = try_change(&repo, |repo| {
            repo.write(&format!("doc/{dir}/x.rs"), "// x\n")
        });
        assert!(records(&output), "{dir}: {}", chosen(&output));
    }
}

#[test]
fn the_journal_and_the_generated_files_are_the_records_tier() {
    let repo = hooked(
        "tier-journal",
        &[
            ("README.md", "база\n"),
            (
                "dacc.toml",
                "derived_paths = \"site/src docs/schema.json\"\n",
            ),
        ],
    );
    for (path, text) in [
        ("doc/journal.toml", STARTED),
        (
            "doc/journal/w-001/20261010T100000Z-started.toml",
            "event = \"started\"\nwork = \"w-001\"\nat = \"2026-10-10T10:00:00Z\"\n",
        ),
        ("CHANGELOG.md", "# Changelog\n"),
        ("AGENTS.md", "# Agents\n"),
        ("site/src/index.md", "# Site\n"),
        ("docs/schema.json", "{}\n"),
    ] {
        let output = try_change(&repo, |repo| repo.write(path, text));
        assert!(records(&output), "{path}: {}", chosen(&output));
    }
}

#[test]
fn every_path_outside_the_list_is_the_commit_tier() {
    let repo = hooked("tier-outside", &[("README.md", "база\n")]);
    // Решение 1: эти виды записей и файлы влияют на код или на права.
    let outside = [
        "doc/rule/r-x.rs",
        "doc/component/c-x.rs",
        "doc/admission/a-x.rs",
        "doc/level/l-x.rs",
        "doc/guarantee/g-x.rs",
        "doc/taxonomy.rs",
        "doc/build.rs",
        "doc/lib.rs",
        "doc/Cargo.toml",
        "doc/dacc.allow",
        "doc/workspace.tsv",
        "doc/export.rs",
        "Cargo.lock",
        "dacc.rules",
        "dacc.allow",
        "build.rs",
        "lib.rs",
        "src/lib.rs",
        "README.md",
        // Неназванный каталог реестра и дальний родственник списка.
        "doc/other/x.rs",
        "doc/adr.rs",
        "docs/adr/x.rs",
        "site/src/index.md",
    ];
    for path in outside {
        let output = try_change(&repo, |repo| repo.write(path, "// x\n"));
        assert!(commit_tier(&output), "{path}: {}", chosen(&output));
        assert!(
            chosen(&output).contains(path),
            "{path}: {}",
            chosen(&output)
        );
    }
    // Манифест рабочего пространства: калитка идёт дальше к cargo, поэтому
    // содержимое негодно и отказ приходит сразу. Настройка читается хуком из
    // рабочего дерева, поэтому её содержимое годно.
    let output = try_change(&repo, |repo| repo.write("Cargo.toml", "not a manifest\n"));
    assert!(commit_tier(&output), "Cargo.toml: {}", chosen(&output));
    let output = try_change(&repo, |repo| {
        repo.write("dacc.toml", "doctest_floor = \"0\"\n")
    });
    assert!(commit_tier(&output), "dacc.toml: {}", chosen(&output));
}

#[test]
fn one_path_of_code_among_records_is_the_commit_tier() {
    let repo = hooked("tier-mixed", &[("README.md", "база\n")]);
    let output = try_change(&repo, |repo| {
        repo.write("doc/work/w-002.rs", "// запись\n");
        repo.write("doc/adr/adr-1.rs", "// запись\n");
        repo.write("src/lib.rs", "// код\n");
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(
        chosen(&output).contains("src/lib.rs"),
        "{}",
        chosen(&output)
    );
}

#[test]
fn deletions_are_judged_like_additions() {
    let repo = hooked(
        "tier-deletions",
        &[
            ("README.md", "база\n"),
            ("doc/work/w-001.rs", "// запись\n"),
            ("doc/rule/r-x.rs", "// правило\n"),
            ("src/lib.rs", "// код\n"),
        ],
    );
    let output = try_change(&repo, |repo| remove(repo, "doc/work/w-001.rs"));
    assert!(records(&output), "{}", chosen(&output));
    let output = try_change(&repo, |repo| remove(repo, "doc/rule/r-x.rs"));
    assert!(commit_tier(&output), "{}", chosen(&output));
    let output = try_change(&repo, |repo| remove(repo, "src/lib.rs"));
    assert!(commit_tier(&output), "{}", chosen(&output));
    // Удаление записи вместе с удалением кода — обычный ярус.
    let output = try_change(&repo, |repo| {
        remove(repo, "doc/work/w-001.rs");
        remove(repo, "src/lib.rs");
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
}

#[test]
fn a_rename_is_judged_by_both_sides() {
    let repo = hooked(
        "tier-renames",
        &[
            ("README.md", "база\n"),
            ("doc/work/w-001.rs", "// запись, достаточно длинная, чтобы git узнал её\n// вторая строка записи\n// третья строка записи\n"),
            ("src/moved.rs", "// код, достаточно длинный, чтобы git узнал его\n// вторая строка кода\n// третья строка кода\n"),
        ],
    );
    // Внутри списка — ярус записей.
    let output = try_change(&repo, |repo| {
        rename(repo, "doc/work/w-001.rs", "doc/adr/adr-1.rs");
    });
    assert!(records(&output), "{}", chosen(&output));
    // Из реестра наружу: старая сторона в списке, новая нет.
    let output = try_change(&repo, |repo| {
        rename(repo, "doc/work/w-001.rs", "src/w-001.rs");
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(
        chosen(&output).contains("src/w-001.rs"),
        "{}",
        chosen(&output)
    );
    // Снаружи в реестр: новая сторона в списке, старая нет.
    let output = try_change(&repo, |repo| {
        rename(repo, "src/moved.rs", "doc/work/moved.rs");
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(
        chosen(&output).contains("src/moved.rs"),
        "{}",
        chosen(&output)
    );
}

#[test]
fn the_registry_directory_comes_from_the_config() {
    let repo = hooked(
        "tier-custom-doc",
        &[
            ("README.md", "база\n"),
            ("dacc.toml", "doc = \"docs/registry\"\n"),
        ],
    );
    let output = try_change(&repo, |repo| {
        repo.write("docs/registry/work/w-1.rs", "// x\n")
    });
    assert!(records(&output), "{}", chosen(&output));
    let output = try_change(&repo, |repo| {
        repo.write("docs/registry/journal.toml", STARTED)
    });
    assert!(records(&output), "{}", chosen(&output));
    // Каталог по умолчанию больше не реестр.
    let output = try_change(&repo, |repo| repo.write("doc/work/w-1.rs", "// x\n"));
    assert!(commit_tier(&output), "{}", chosen(&output));
    let output = try_change(&repo, |repo| {
        repo.write("docs/registry/rule/r-1.rs", "// x\n")
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
}

#[test]
fn derived_paths_are_a_file_or_a_directory_of_the_config_only() {
    let repo = hooked(
        "tier-derived",
        &[
            ("README.md", "база\n"),
            ("dacc.toml", "derived_paths = \"site/src schema.json\"\n"),
        ],
    );
    for path in ["site/src/a/b.md", "schema.json"] {
        let output = try_change(&repo, |repo| repo.write(path, "x\n"));
        assert!(records(&output), "{path}: {}", chosen(&output));
    }
    for path in ["site/srcs/a.md", "site/other.md", "schema.json.bak"] {
        let output = try_change(&repo, |repo| repo.write(path, "x\n"));
        assert!(commit_tier(&output), "{path}: {}", chosen(&output));
    }
}

#[test]
fn a_landing_in_the_journal_is_the_commit_tier() {
    let repo = hooked(
        "tier-landing",
        &[("README.md", "база\n"), ("doc/journal.toml", STARTED)],
    );
    // Событие started дописано — записи.
    let output = try_change(&repo, |repo| {
        repo.write("doc/journal.toml", &format!("{STARTED}\n{STARTED}"));
    });
    assert!(records(&output), "{}", chosen(&output));
    // Событие landed дописано — приземление идёт как раньше.
    let output = try_change(&repo, |repo| {
        repo.write("doc/journal.toml", &format!("{STARTED}\n{LANDED}"));
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(chosen(&output).contains("landing"), "{}", chosen(&output));
    // Приземление, лежащее в журнале с самого начала, новым не считается.
    let repo = hooked(
        "tier-landing-old",
        &[
            ("README.md", "база\n"),
            ("doc/journal.toml", &format!("{STARTED}\n{LANDED}")),
        ],
    );
    let output = try_change(&repo, |repo| {
        repo.write("doc/work/w-002.rs", "// запись\n");
    });
    assert!(records(&output), "{}", chosen(&output));
}

#[test]
fn a_landing_is_found_by_the_journal_not_by_the_path() {
    // Приземление в файле прежнего каталога журнала и в журнале другой
    // работы: путь тот же, что у записей, а вид события решает.
    let repo = hooked("tier-landing-dir", &[("README.md", "база\n")]);
    let output = try_change(&repo, |repo| {
        repo.write(
            "doc/journal/w-001/20261010T100000Z-landed.toml",
            "event = \"landed\"\nwork = \"w-001\"\nat = \"2026-10-10T10:00:00Z\"\ncommit = \"self\"\ntree = \"0000000000000000000000000000000000000000\"\n",
        );
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
    // Журнал, который не читается, — сомнение, а сомнение ведёт на длинный ярус.
    let output = try_change(&repo, |repo| {
        repo.write("doc/journal.toml", "[[events]\nbroken\n")
    });
    assert!(commit_tier(&output), "{}", chosen(&output));
}

#[test]
fn the_first_commit_is_the_commit_tier() {
    let repo = hooked_empty("tier-first");
    repo.write("doc/work/w-001.rs", "// запись\n");
    repo.git(&["add", "-A"]);
    let (code, output) = attempt(&repo, &[]);
    assert_ne!(code, 0, "{output}");
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(chosen(&output).contains("HEAD"), "{}", chosen(&output));
}

#[test]
fn a_merge_is_the_commit_tier() {
    let repo = hooked("tier-merge", &[("README.md", "база\n")]);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("doc/work/side.rs", "// запись ветки\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "ветка"]);
    repo.git(&["checkout", "-q", "-"]);
    repo.write("doc/work/main.rs", "// запись главной\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "главная"]);
    repo.git(&["merge", "-q", "--no-commit", "--no-ff", "side"]);
    let (code, output) = attempt(&repo, &[]);
    assert_ne!(code, 0, "{output}");
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(chosen(&output).contains("merge"), "{}", chosen(&output));
    repo.git(&["merge", "--abort"]);
    // Контроль: тот же путь записи вне слияния — ярус записей.
    let output = try_change(&repo, |repo| repo.write("doc/work/third.rs", "// запись\n"));
    assert!(records(&output), "{}", chosen(&output));
}

#[test]
fn a_project_with_its_own_gate_command_is_the_commit_tier() {
    let repo = hooked(
        "tier-gate-command",
        &[
            ("README.md", "база\n"),
            ("dacc.toml", "gate_command = \"true\"\n"),
        ],
    );
    let output = try_change(&repo, |repo| repo.write("doc/work/w-1.rs", "// x\n"));
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(
        chosen(&output).contains("gate_command"),
        "{}",
        chosen(&output)
    );
}

#[test]
fn the_environment_flag_turns_the_records_tier_off() {
    let repo = hooked("tier-env", &[("README.md", "база\n")]);
    let write = |repo: &TempRepo| repo.write("doc/work/w-1.rs", "// x\n");
    let output = try_change_env(&repo, &[("DACC_COMMIT_TIER", "1")], write);
    assert!(commit_tier(&output), "{}", chosen(&output));
    assert!(
        chosen(&output).contains("--commit-tier"),
        "{}",
        chosen(&output)
    );
    // Нуль и пустое значение флага не включают.
    for value in ["0", ""] {
        let output = try_change_env(&repo, &[("DACC_COMMIT_TIER", value)], write);
        assert!(records(&output), "{value:?}: {}", chosen(&output));
    }
}

#[test]
fn an_empty_commit_is_the_commit_tier() {
    let repo = hooked("tier-empty", &[("README.md", "база\n")]);
    let (code, output) = attempt(&repo, &[]);
    // Нечего коммитить: git не доходит до хука, а с --allow-empty доходит.
    assert_ne!(code, 0, "{output}");
    let run = common::clean("git")
        .current_dir(&repo.root)
        .args(["commit", "-q", "--allow-empty", "-m", "пустой"])
        .output()
        .expect("git не запустился");
    let text =
        String::from_utf8_lossy(&run.stdout).into_owned() + &String::from_utf8_lossy(&run.stderr);
    assert!(commit_tier(&text), "{}", chosen(&text));
}
