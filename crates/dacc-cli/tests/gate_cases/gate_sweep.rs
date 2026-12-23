//! Журнал использования и чистка в калитке (работа w-build-dir-sweep, ADR-2026-086): шаги с JSON
//! дописывают хэши в `dacc-sweep/used.tsv` каталога сборки калитки, а в конце прогона, при любом
//! вердикте, ключ `sweep_keep_days` включает чистку; сбой чистки вердикта не меняет.

use crate::common;

use common::gate_probe::{
    ancient, fake_cargo, probe, probe_real, refused_at_the_test_step, script, FAKE_NEXTEST,
};
use common::TempRepo;
use std::fs;

/// Каталог сборки калитки рабочего дерева.
const BUILD: &str = "target/gate-tree";

/// Запись `deps`, которой не называл ни один прогон.
const STRAY: &str = "target/gate-tree/debug/deps/libstray-fedcba9876543210.rmeta";

const ONE_TEST: &str = "#[test]\nfn fine() {}\n";

fn tree(name: &str, config: &str) -> TempRepo {
    let repo = probe_real(name, "", &[("tests/one.rs", ONE_TEST)], "");
    repo.write("dacc.toml", &format!("doctest_floor = \"0\"\n{config}"));
    ancient(&repo, STRAY);
    repo
}

fn journal(repo: &TempRepo) -> String {
    fs::read_to_string(repo.path(&format!("{BUILD}/dacc-sweep/used.tsv"))).unwrap_or_default()
}

#[test]
fn with_the_key_the_gate_records_what_it_built_and_sweeps_what_nobody_used() {
    let repo = tree("sweep-gate-key", "sweep_keep_days = \"3\"\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(!repo.path(STRAY).exists(), "{}", run.output());
    let journal = journal(&repo);
    assert!(journal.lines().count() > 0, "журнал пуст");
    assert!(!journal.contains("fedcba9876543210"), "{journal}");
    assert!(run.stderr.contains("removed 1 entries"), "{}", run.stderr);
    // Вердикт последней строкой стандартного вывода, как и прежде.
    assert!(run.verdict().starts_with("GATE OK"), "{}", run.output());
}

#[test]
fn a_refused_gate_sweeps_too_and_keeps_its_verdict() {
    let repo = tree(
        "sweep-gate-refused",
        "sweep_keep_days = \"3\"\ntests_floor = \"2\"\n",
    );
    let run = repo.tool(&["gate"]);
    refused_at_the_test_step(&run);
    assert!(!repo.path(STRAY).exists(), "{}", run.output());
    assert!(journal(&repo).lines().count() > 0);
}

#[test]
fn without_the_key_the_journal_is_written_and_nothing_is_swept() {
    let repo = tree("sweep-gate-nokey", "");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(repo.path(STRAY).exists());
    assert!(journal(&repo).lines().count() > 0);
    assert!(!run.stderr.contains("sweep:"), "{}", run.stderr);
}

#[test]
fn a_journal_that_cannot_be_written_does_not_change_the_verdict() {
    let repo = tree("sweep-gate-broken", "sweep_keep_days = \"3\"\n");
    // На месте каталога журнала — файл: запись сбоит, чистка идёт по пустому журналу.
    repo.write(&format!("{BUILD}/dacc-sweep"), "not a directory");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("GATE OK"), "{}", run.output());
    assert!(
        run.stderr.contains("sweep: the usage journal"),
        "{}",
        run.stderr
    );
}

/// Запись `deps` каталога сборки шага атак: у него нет JSON, и чистке он не принадлежит.
const ATTACKS_STRAY: &str = "target/gate-tree-attacks/debug/deps/libstray-fedcba9876543210.rmeta";

#[test]
fn a_step_without_json_neither_writes_a_journal_nor_brings_its_directory_to_the_sweep() {
    let repo = tree("sweep-gate-no-json", "sweep_keep_days = \"3\"\n");
    ancient(&repo, ATTACKS_STRAY);
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        repo.path(ATTACKS_STRAY).exists(),
        "каталог шага без JSON не чистится: {}",
        run.output()
    );
    assert!(!repo
        .path("target/gate-tree-attacks/dacc-sweep/used.tsv")
        .exists());
    assert!(
        !repo.path("target/gate-tree-attacks/dacc-sweep").exists(),
        "шаг без JSON не берёт замок и не заводит каталог журнала: {}",
        run.output()
    );
    assert!(!repo.path(STRAY).exists(), "каталог шагов с JSON чистится");
}

#[test]
fn a_lock_held_by_a_neighbour_at_the_end_of_the_gate_skips_the_directory_and_sets_no_mark() {
    let repo = tree("sweep-gate-busy", "sweep_keep_days = \"3\"\n");
    // Сосед (этот тест) собирает в том же каталоге: общие замки уживаются, чистка конца прогона нет.
    let place = repo.path(&format!("{BUILD}/dacc-sweep"));
    fs::create_dir_all(&place).expect("каталог журнала");
    let neighbour = fs::File::create(place.join("use.lock")).expect("замок");
    neighbour.lock_shared().expect("общий замок соседа");
    let run = repo.tool(&["gate"]);
    drop(neighbour);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("GATE OK"), "{}", run.output());
    assert!(repo.path(STRAY).exists(), "каталог занят — записи на месте");
    assert!(
        run.stderr.contains("skipped (dacc build in progress)"),
        "{}",
        run.stderr
    );
    assert!(!place.join("swept").exists(), "после пропуска отметки нет");
}

/// Подставной `cargo`: на `clippy` (шаг с JSON) зовёт `cargo dacc sweep` соседом, пока шаг ещё держит каталог.
const CARGO_WITH_A_NEIGHBOUR_SWEEP: &str = "#!/bin/sh\ncase \"$1\" in\n    clippy) \"$DACC_BIN\" sweep > \"$SWEEP_OUT\" 2>&1; exit 0 ;;\n    nextest) exit 1 ;;\nesac\nexit 0\n";

#[test]
fn a_step_holds_the_build_directory_from_the_start_of_cargo_so_a_neighbour_sweep_skips_it() {
    let repo = probe("sweep-gate-neighbour", "", &[], "");
    repo.write("dacc.toml", "sweep_keep_days = \"3\"\n");
    // У каталога сборки калитки есть журнал и профиль: соседняя чистка его допускает.
    repo.write(&format!("{BUILD}/dacc-sweep/used.tsv"), "");
    repo.write(&format!("{BUILD}/debug/.fingerprint/keep"), "");
    ancient(&repo, STRAY);
    let bin = repo.beside("bin");
    fs::create_dir_all(&bin).expect("каталог подмены");
    fake_cargo(&bin.join("cargo"), CARGO_WITH_A_NEIGHBOUR_SWEEP);
    script(&bin.join("cargo-nextest"), FAKE_NEXTEST);
    let out = repo.outside("sweep.out", "");
    let path = repo.path_with(&bin);
    let (out_text, bin_text) = (out.display().to_string(), common::BIN);
    let env = [
        ("PATH", path.as_str()),
        ("SWEEP_OUT", out_text.as_str()),
        ("DACC_BIN", bin_text),
    ];
    let run = repo.tool_env(&["gate"], &env);
    refused_at_the_test_step(&run);
    let said = fs::read_to_string(&out).expect("ответ соседней чистки");
    assert!(said.contains("skipped (dacc build in progress)"), "{said}");
    // Запись уйдёт позже, чисткой самого прогона, когда шаг отпустил каталог; соседу она недоступна.
    assert!(!said.contains("removed 1 entries"), "{said}");
}
