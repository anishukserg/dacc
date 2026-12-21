//! Выгрузка дерева проверки идёт под замком (работа w-gate-export-lock).
//!
//! Хук pre-commit выгружает индекс коммита в `.git/dacc-gate/tree`: каталог
//! стирается и выгружается заново, и лишь затем калитка берёт замок каталога
//! сборки. Два одновременных хука в одном каталоге git успевали подменить друг
//! другу файлы: второй выгружал свой индекс поверх дерева, на котором первый
//! ещё гонял шаги, а потом ждал замок сборки. Теперь замок выгрузки
//! (`.git/dacc-export.lock`) берётся до выгрузки и держится до конца калитки.
//!
//! Сценарии подменяют `cargo` скриптом: калитка исполняет те же шаги, а тест
//! видит, какие файлы дерева лежат под шагом.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

/// Журнал `cargo test --doc` с двумя прошедшими атаками.
const CLEAN: &str = "   Doc-tests probe

running 2 tests
test src/lib.rs - probe (line 3) - compile fail ... ok
test src/lib.rs - probe (line 9) - compile fail ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

";

/// Скрипт вместо `cargo`. Шаг атак — единственный, что смотрит на дерево: он
/// записывает в `FAKE_SEEN_LOG` начало, ждёт до `FAKE_HOLD` десятых секунды, пока
/// `marker.txt` дерева остаётся своим (`GATE_ID`), и записывает, чей маркер видит.
/// Чужая выгрузка поверх дерева обрывает ожидание сразу.
const FAKE_CARGO: &str = r#"#!/bin/sh
case "$*" in
nextest\ *)
    # Прогон без тестов, как его печатает nextest: калитка требует итог.
    echo '    Starting 0 tests across 1 binary'
    echo '     Summary [   0.000s] 0 tests run: 0 passed, 0 skipped'
    ;;
*probe/Cargo.toml*)
    echo 'Some expected error codes were not found: ["E0080"]'
    echo 'test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out'
    ;;
*--workspace*--doc*)
    echo "$GATE_ID started" >> "$FAKE_SEEN_LOG"
    held=0
    while [ "$(cat marker.txt)" = "$GATE_ID" ] && [ "$held" -lt "${FAKE_HOLD:-0}" ]; do
        sleep 0.1
        held=$((held + 1))
    done
    echo "$GATE_ID sees $(cat marker.txt)" >> "$FAKE_SEEN_LOG"
    cat "$FAKE_ATTACK_LOG"
    ;;
esac
exit 0
"#;

/// Репозиторий с минимальным крейтом, точным полом 2 и маркером `base`; каталог
/// с подменным `cargo` и значение PATH, в котором он первый.
fn hook_repo(name: &str) -> (TempRepo, String) {
    // Шаг тестов калитки зовёт настоящий cargo-nextest, подменён только cargo.
    common::tools::require_tool("cargo-nextest");
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("dacc.toml", "doctest_floor = \"2\"\n");
    repo.write("marker.txt", "base\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): база"]);
    let bin = repo.beside("bin");
    fs::create_dir_all(&bin).expect("каталог подмены");
    let cargo = bin.join("cargo");
    fs::write(&cargo, FAKE_CARGO).expect("скрипт подмены");
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).expect("права подмены");
    let path = repo.path_with(&bin);
    (repo, path)
}

/// Индекс `index` с маркером `marker.txt`, равным `text`: хук с таким
/// `GIT_INDEX_FILE` выгружает именно его.
fn stage_marker(repo: &TempRepo, index: &Path, text: &str) {
    repo.write("marker.txt", &format!("{text}\n"));
    let status = common::clean("git")
        .current_dir(&repo.root)
        .env("GIT_INDEX_FILE", index)
        .args(["add", "marker.txt"])
        .status()
        .expect("git не запустился");
    assert!(status.success(), "git add marker.txt в {}", index.display());
}

/// Ждёт строку в журнале меток, не дольше срока.
fn wait_for_line(log: &Path, line: &str) {
    let started = Instant::now();
    while !fs::read_to_string(log).is_ok_and(|text| text.lines().any(|seen| seen == line)) {
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "в журнале меток не появилась строка `{line}`"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn two_concurrent_hooks_do_not_swap_each_others_trees() {
    // Хук A выгрузил индекс с маркером A и гоняет шаг атак, ожидая чужую выгрузку.
    // Хук B стартует, когда шаг A уже идёт, и выгружает индекс с маркером B в тот
    // же каталог. Прежний хук B стирал и выгружал дерево до замка сборки, и шаг
    // A видел маркер B. Теперь B ждёт замок выгрузки до конца калитки A.
    let (repo, path) = hook_repo("export-lock-hooks");
    let main_index = repo.path(".git/index");
    stage_marker(&repo, &main_index, "A");
    let index_b = repo.path(".git/index-b");
    fs::copy(&main_index, &index_b).expect("индекс B");
    stage_marker(&repo, &index_b, "B");
    let log = repo.outside("attacks.fake", CLEAN);
    let seen = repo.outside("seen.log", "");
    let env = |id: &'static str, hold: &'static str| {
        [
            ("PATH", path.as_str()),
            ("FAKE_ATTACK_LOG", log.to_str().unwrap()),
            ("FAKE_SEEN_LOG", seen.to_str().unwrap()),
            ("GATE_ID", id),
            ("FAKE_HOLD", hold),
        ]
    };

    let (first, second) = thread::scope(|scope| {
        let first = scope.spawn(|| repo.tool_env(&["hook", "pre-commit"], &env("A", "20")));
        wait_for_line(&seen, "A started");
        let mut env_b = env("B", "0").to_vec();
        env_b.push(("GIT_INDEX_FILE", index_b.to_str().unwrap()));
        let second = repo.tool_env(&["hook", "pre-commit"], &env_b);
        (first.join().expect("хук A"), second)
    });

    let seen = fs::read_to_string(&seen).expect("журнал меток");
    assert!(
        seen.lines().any(|line| line == "A sees A"),
        "под шагом хука A лежат файлы чужой выгрузки:\n{seen}"
    );
    assert!(
        seen.lines().any(|line| line == "B sees B"),
        "под шагом хука B лежат чужие файлы:\n{seen}"
    );
    assert_eq!(first.code, 0, "{}", first.output());
    assert_eq!(second.code, 0, "{}", second.output());
}

#[test]
fn a_hook_waits_for_the_export_lock_before_touching_the_export_directory() {
    // Замок держит живой процесс (сам тест), ожидание — секунда. Хук отказывает,
    // называет держателя и не стирает и не выгружает каталог: дерево, на котором
    // держатель гоняет шаги, остаётся его.
    let (repo, path) = hook_repo("export-lock-refusal");
    stage_marker(&repo, &repo.path(".git/index"), "B");
    let tree = repo.path(".git/dacc-gate/tree");
    fs::create_dir_all(&tree).expect("каталог выгрузки держателя");
    let sentinel: PathBuf = tree.join("holder.txt");
    fs::write(&sentinel, "файл держателя\n").expect("файл держателя");
    fs::write(
        repo.path(".git/dacc-export.lock"),
        format!("{}\n", std::process::id()),
    )
    .expect("замок выгрузки");
    let log = repo.outside("attacks.fake", CLEAN);
    let seen = repo.outside("seen.log", "");

    let run = repo.tool_env(
        &["hook", "pre-commit"],
        &[
            ("PATH", &path),
            ("FAKE_ATTACK_LOG", log.to_str().unwrap()),
            ("FAKE_SEEN_LOG", seen.to_str().unwrap()),
            ("GATE_ID", "B"),
            ("DACC_GATE_LOCK_WAIT", "1"),
        ],
    );

    assert_eq!(run.code, 2, "{}", run.output());
    let output = run.output();
    assert!(
        output.contains("export lock") && output.contains("held by process"),
        "{output}"
    );
    assert!(sentinel.exists(), "хук стёр файл держателя до замка");
    assert!(!tree.join("marker.txt").exists(), "хук выгрузил до замка");
    assert_eq!(
        fs::read_to_string(&seen).unwrap(),
        "",
        "шаги не запускались"
    );
}
