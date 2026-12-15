//! Рабочее дерево и дерево коммита не делят каталог сборки калитки (работа
//! w-gate-tree-isolation). Прогон без аргумента дерева проверяет рабочее
//! дерево, хук pre-commit передаёт выгруженное дерево коммита; оба собирались в
//! один `target/gate` с одним хэшем единицы, и свежесть решали времена
//! изменения файлов двух деревьев: cargo объявлял единицу `Fresh`, и тесты шли
//! по бинарю чужого дерева. Выгрузка хука держит времена совпадающих файлов
//! (`sync`), поэтому её файлы старше сборки рабочего дерева — образ этой гонки
//! тот же, что у `gate_target`: копия дерева с давними временами файлов.
//!
//! Прогоны настоящие, на пробном крейте. Ложный проход: коммит ломает тест,
//! починка лежит только в рабочем дереве. Ложный отказ: красный тест лежит
//! только в рабочем дереве, дерево коммита зелёное.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::duration_suboptimal_units,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 6 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::{Run, TempRepo};
use std::fs::{self, File};
use std::time::{Duration, UNIX_EPOCH};

const LIB_TWO: &str =
    "//! Probe crate for the gate.\n\n/// Значение.\npub fn value() -> u32 {\n    2\n}\n";

const LIB_THREE: &str =
    "//! Probe crate for the gate.\n\n/// Значение.\npub fn value() -> u32 {\n    3\n}\n";

const TEST_TWO: &str = "#[test]\nfn value_is_expected() {\n    assert_eq!(probe::value(), 2);\n}\n";

const TEST_THREE: &str =
    "#[test]\nfn value_is_expected() {\n    assert_eq!(probe::value(), 3);\n}\n";

/// Пробный крейт, закоммиченный как есть: это дерево коммита.
fn probe_repo(name: &str, lib: &str, test: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", lib);
    repo.write("tests/value.rs", test);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "база"]);
    repo
}

/// Выгрузка хука: копия отслеживаемых файлов, у которых время изменения старше
/// любой сборки, — как у файлов, что `sync` не перезаписал.
fn commit_tree(repo: &TempRepo) -> String {
    let to = repo.beside("commit-tree");
    let old = UNIX_EPOCH + Duration::from_secs(86_400);
    for file in repo.git(&["ls-files"]).lines() {
        let target = to.join(file);
        fs::create_dir_all(target.parent().expect("у файла есть каталог")).expect("каталог копии");
        fs::copy(repo.path(file), &target).expect("файл не скопирован");
        File::options()
            .write(true)
            .open(&target)
            .and_then(|handle| handle.set_modified(old))
            .expect("время изменения не выставлено");
    }
    to.to_str().expect("путь в UTF-8").to_owned()
}

/// Калитка в дешёвом виде: она создаёт каталог сборки сразу при открытии, до
/// первого шага, и отказывает на свёртке журнала — этого хватает, чтобы
/// увидеть выбор каталога и замка, не гоняя cargo.
fn cheap(repo: &TempRepo, args: &[&str]) -> Run {
    let mut all = vec!["gate", "--journal-only"];
    all.extend_from_slice(args);
    repo.tool_env(&all, &[("DACC_GATE_LOCK_WAIT", "1")])
}

fn is_dir(repo: &TempRepo, relative: &str) -> bool {
    repo.path(relative).is_dir()
}

fn hold_lock(repo: &TempRepo, directory: &str) {
    let dir = repo.path(directory);
    fs::create_dir_all(&dir).expect("каталог сборки");
    fs::write(dir.join("gate.lock"), format!("{}\n", std::process::id())).expect("замок");
}

fn refused_by_lock(run: &Run) -> bool {
    run.code == 2
        && run.verdict().contains("gate lock")
        && run.verdict().contains("held by process")
}

/// Ложный проход: тест дерева коммита падает на честной сборке, а в рабочем
/// дереве лежит починка. Калитка коммита обязана отказать, а не пройти по
/// бинарю рабочего дерева.
#[test]
fn the_commit_tree_gate_fails_a_broken_test_after_a_green_working_tree_run() {
    let repo = probe_repo("gate-tree-false-pass", LIB_TWO, TEST_THREE);
    let tree = commit_tree(&repo);
    repo.write("src/lib.rs", LIB_THREE);

    let work = repo.tool(&["gate"]);
    assert_eq!(work.code, 0, "the working tree is green: {}", work.output());
    let commit = repo.tool(&["gate", &tree]);
    assert_eq!(
        commit.code,
        1,
        "the commit tree expects 3 but passed — the working tree binary was reused: {}",
        commit.output()
    );
    assert!(
        commit.verdict().contains("cargo nextest run"),
        "{}",
        commit.output()
    );

    // Каталоги: у рабочего дерева и у дерева коммита свои, производный каталог
    // атак рабочего дерева несёт его суффикс (до атак дерево коммита не дошло).
    for built in [
        "target/gate-tree",
        "target/gate-tree-attacks",
        "target/gate",
    ] {
        assert!(is_dir(&repo, built), "{built} не создан");
    }
    assert!(!is_dir(&repo, "target/gate-attacks"));
}

/// Ложный отказ: красный тест лежит только в рабочем дереве (написан раньше
/// кода), а дерево коммита зелёное. Калитка коммита обязана пройти, а не
/// повторить отказ рабочего дерева.
#[test]
fn the_commit_tree_gate_passes_after_a_red_working_tree_run() {
    let repo = probe_repo("gate-tree-false-refusal", LIB_TWO, TEST_TWO);
    let tree = commit_tree(&repo);
    repo.write("tests/value.rs", TEST_THREE);

    let work = repo.tool(&["gate"]);
    assert_eq!(work.code, 1, "{}", work.output());
    assert!(
        work.verdict().contains("cargo nextest run"),
        "{}",
        work.output()
    );

    let commit = repo.tool(&["gate", &tree]);
    assert_eq!(
        commit.code,
        0,
        "the commit tree is green but failed on the working tree test: {}",
        commit.output()
    );
}

/// Контроль: рабочее дерево с новым кодом и новым тестом зелёное, дерево
/// коммита со старым кодом и старым тестом — тоже. На этом образе чужой бинарь
/// отказа не даёт (он зелёный сам), и до правки тест зелёный.
#[test]
fn a_new_code_and_a_new_test_in_the_working_tree_leave_the_commit_tree_green() {
    let repo = probe_repo("gate-tree-control", LIB_TWO, TEST_TWO);
    let tree = commit_tree(&repo);
    repo.write("src/lib.rs", LIB_THREE);
    repo.write("tests/value.rs", TEST_THREE);

    let work = repo.tool(&["gate"]);
    assert_eq!(work.code, 0, "{}", work.output());
    let commit = repo.tool(&["gate", &tree]);
    assert_eq!(commit.code, 0, "{}", commit.output());
}

/// Каталог выбирается деревом: рабочее — `target/gate-tree`, выгрузка хука —
/// `target/gate`, явный `--build` главнее обоих.
#[test]
fn the_build_directory_follows_the_tree_and_an_explicit_build_wins() {
    let repo = probe_repo("gate-tree-directories", LIB_TWO, TEST_TWO);
    let tree = commit_tree(&repo);
    let root = repo.root.to_str().expect("путь в UTF-8").to_owned();
    let built = |repo: &TempRepo| {
        let found = ["gate", "gate-tree", "gate-land"]
            .into_iter()
            .filter(|name| is_dir(repo, &format!("target/{name}")))
            .collect::<Vec<_>>();
        let _ = fs::remove_dir_all(repo.path("target"));
        found
    };

    cheap(&repo, &[]);
    assert_eq!(built(&repo), ["gate-tree"], "рабочее дерево");
    // Корень репозитория, названный явно, — то же рабочее дерево.
    cheap(&repo, &[&root]);
    assert_eq!(built(&repo), ["gate-tree"], "корень назван явно");
    cheap(&repo, &[&tree]);
    assert_eq!(built(&repo), ["gate"], "выгрузка хука");
    cheap(&repo, &["--build", "land", &tree]);
    assert_eq!(built(&repo), ["gate-land"], "приземление");
    cheap(&repo, &["--build", "land"]);
    assert_eq!(
        built(&repo),
        ["gate-land"],
        "явный --build у рабочего дерева"
    );
    cheap(&repo, &["--build", "tree", &tree]);
    assert_eq!(built(&repo), ["gate-tree"], "явный --build у выгрузки");
}

/// Замок сборки у каждого каталога свой: идущий прогон рабочего дерева не
/// держит калитку коммита и наоборот.
#[test]
fn each_build_directory_has_its_own_lock() {
    let repo = probe_repo("gate-tree-locks", LIB_TWO, TEST_TWO);
    let tree = commit_tree(&repo);

    hold_lock(&repo, "target/gate-tree");
    let work = cheap(&repo, &[]);
    assert!(refused_by_lock(&work), "{}", work.output());
    assert!(work.stderr.contains("gate-tree"), "{}", work.output());
    let commit = cheap(&repo, &[&tree]);
    assert!(!refused_by_lock(&commit), "{}", commit.output());
    fs::remove_file(repo.path("target/gate-tree/gate.lock")).expect("замок снят");

    hold_lock(&repo, "target/gate");
    let commit = cheap(&repo, &[&tree]);
    assert!(refused_by_lock(&commit), "{}", commit.output());
    let work = cheap(&repo, &[]);
    assert!(!refused_by_lock(&work), "{}", work.output());
}
