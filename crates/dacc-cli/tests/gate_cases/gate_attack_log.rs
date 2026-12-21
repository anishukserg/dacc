//! Число атак калитки детерминировано (работа w-attack-count-flake).
//!
//! Журнал шага атак — `target/gate-tree/attacks.log`, общий для всех прогонов
//! калитки в одном рабочем дереве: каждый прогон открывает его заново
//! (`File::create` — усечение без дозаписи) и пишет со своего смещения. Два
//! прогона поверх одного каталога сборки перемешивали журнал: после конца
//! второго оставался хвост первого, и счёт прошедших атак на неизменном дереве
//! расходился с настоящим (в опыте: 74 и 72 при настоящих 73). Калитка с
//! точным полом отказывала «выше пола», а `work done` по этому отказу
//! поднимал пол в dacc.toml до чужого числа.
//!
//! Сценарии подменяют `cargo` скриптом: калитка исполняет те же шаги, но
//! журнал атак и порядок прогонов задаёт тест.
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

/// Журнал `cargo test --doc` с двумя прошедшими атаками.
const CLEAN: &str = "   Compiling probe v0.1.0 (/tree)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.50s
   Doc-tests probe

running 2 tests
test src/lib.rs - probe (line 3) - compile fail ... ok
test src/lib.rs - probe (line 9) - compile fail ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

";

/// Блок крейта целиком, как он стоит в журнале.
const BLOCK: &str = "   Doc-tests probe

running 2 tests
test src/lib.rs - probe (line 3) - compile fail ... ok
test src/lib.rs - probe (line 9) - compile fail ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

";

/// Скрипт вместо `cargo`: проба кодов получает честный отказ с одной атакой на
/// неверный код, шаг атак — журнал из `FAKE_ATTACK_LOG`, остальные шаги
/// проходят. `FAKE_ORDER_LOG` получает метки начала и конца каждого запуска.
const FAKE_CARGO: &str = r#"#!/bin/sh
if [ -n "$FAKE_ORDER_LOG" ]; then
    echo "$GATE_ID start" >> "$FAKE_ORDER_LOG"
    sleep 0.3
    echo "$GATE_ID end" >> "$FAKE_ORDER_LOG"
fi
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
    cat "$FAKE_ATTACK_LOG"
    ;;
esac
exit 0
"#;

/// Репозиторий с минимальным крейтом и точным полом `floor`, каталог с
/// подменным `cargo` и значение PATH, в котором он первый.
fn gate_repo(name: &str, floor: usize) -> (TempRepo, String) {
    // Шаг тестов калитки зовёт настоящий cargo-nextest, подменён только cargo.
    common::tools::require_tool("cargo-nextest");
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("dacc.toml", &format!("doctest_floor = \"{floor}\"\n"));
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

/// Файл с журналом атак для подменного `cargo`.
fn attack_log(repo: &TempRepo, text: &str) -> PathBuf {
    repo.outside("attacks.fake", text)
}

#[test]
fn a_clean_attack_log_is_counted_exactly() {
    let (repo, path) = gate_repo("attack-log-clean", 2);
    let log = attack_log(&repo, CLEAN);
    let run = repo.tool_env(
        &["gate"],
        &[("PATH", &path), ("FAKE_ATTACK_LOG", log.to_str().unwrap())],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().contains("attacks 2"), "{}", run.output());
}

#[test]
fn a_crate_root_attack_counts_toward_the_exact_floor() {
    // Работа w-crate-root-attacks: rustdoc пишет doctest корня крейта без имени
    // элемента (`src/lib.rs - (line 3)`). Две атаки — корня и элемента — дают 2.
    let (repo, path) = gate_repo("attack-log-crate-root", 2);
    let root = CLEAN.replace(
        "test src/lib.rs - probe (line 3) - compile fail ... ok",
        "test src/lib.rs - (line 3) - compile fail ... ok",
    );
    assert_ne!(root, CLEAN, "строка корня подставлена");
    let log = attack_log(&repo, &root);
    let run = repo.tool_env(
        &["gate"],
        &[("PATH", &path), ("FAKE_ATTACK_LOG", log.to_str().unwrap())],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().contains("attacks 2"), "{}", run.output());
}

#[test]
fn a_duplicated_crate_block_is_refused_not_counted() {
    // Два прогона писали один журнал: блок крейта стоит в нём дважды. Прежний
    // счёт складывал оба блока и объявлял «4 выше пола 2».
    let (repo, path) = gate_repo("attack-log-duplicate", 2);
    let log = attack_log(&repo, &format!("{CLEAN}{BLOCK}"));
    let run = repo.tool_env(
        &["gate"],
        &[("PATH", &path), ("FAKE_ATTACK_LOG", log.to_str().unwrap())],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().contains("attacks log is inconsistent"),
        "{}",
        run.output()
    );
    // Отказ не называет «выше пола»: по такому тексту `work done` поднял бы
    // точный пол в dacc.toml до числа из испорченного журнала.
    assert!(
        !run.verdict().contains("above the exact floor"),
        "{}",
        run.output()
    );
}

#[test]
fn a_stale_tail_of_another_run_is_refused_not_counted() {
    // Опыт воспроизведения: после конца журнала второго прогона остался хвост
    // первого — оборванная строка, чужой итог блока и целый блок.
    let (repo, path) = gate_repo("attack-log-tail", 2);
    let tail = "ome (line 83) ... ok\ntest src/lib.rs - probe (line 9) - compile fail ... ok\n\ntest result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s\n\n   Doc-tests demo_doc\n\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";
    let log = attack_log(&repo, &format!("{CLEAN}{tail}"));
    let run = repo.tool_env(
        &["gate"],
        &[("PATH", &path), ("FAKE_ATTACK_LOG", log.to_str().unwrap())],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().contains("attacks log is inconsistent"),
        "{}",
        run.output()
    );
}

#[test]
fn two_gate_runs_on_one_build_directory_do_not_overlap() {
    // Прогоны калитки делят каталог сборки и журналы шагов: второй ждёт
    // первого, и записи подменного cargo не перемежаются.
    let (repo, path) = gate_repo("attack-log-serial", 2);
    let log = attack_log(&repo, CLEAN);
    let order = repo.outside("order.log", "");
    let results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for id in ["A", "B"] {
            let (repo, path, log, order, results) = (&repo, &path, &log, &order, &results);
            scope.spawn(move || {
                if id == "B" {
                    thread::sleep(Duration::from_millis(500));
                }
                let run = repo.tool_env(
                    &["gate"],
                    &[
                        ("PATH", path),
                        ("FAKE_ATTACK_LOG", log.to_str().unwrap()),
                        ("FAKE_ORDER_LOG", order.to_str().unwrap()),
                        ("GATE_ID", id),
                    ],
                );
                results.lock().unwrap().push((id, run.code, run.output()));
            });
        }
    });
    for (id, code, output) in results.into_inner().unwrap() {
        assert_eq!(code, 0, "gate {id}: {output}");
    }
    let order = fs::read_to_string(&order).expect("метки порядка");
    let ids: Vec<&str> = order
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    let switches = ids.windows(2).filter(|pair| pair[0] != pair[1]).count();
    assert_eq!(
        switches, 1,
        "прогоны калитки перемежаются на одном каталоге сборки:\n{order}"
    );
}

#[test]
fn a_gate_run_waits_for_the_build_directory_and_refuses_after_the_wait() {
    // Держатель жив (процесс самого теста), ожидание — секунда: отказ называет
    // держателя и не запускает ни одного шага cargo.
    let (repo, path) = gate_repo("attack-log-lock-timeout", 2);
    let log = attack_log(&repo, CLEAN);
    let order = repo.outside("order.log", "");
    let target = repo.path("target/gate-tree");
    fs::create_dir_all(&target).expect("каталог сборки");
    fs::write(
        target.join("gate.lock"),
        format!("{}\n", std::process::id()),
    )
    .expect("блокировка");
    let run = repo.tool_env(
        &["gate"],
        &[
            ("PATH", &path),
            ("FAKE_ATTACK_LOG", log.to_str().unwrap()),
            ("FAKE_ORDER_LOG", order.to_str().unwrap()),
            ("GATE_ID", "A"),
            ("DACC_GATE_LOCK_WAIT", "1"),
        ],
    );
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().contains("gate lock") && run.verdict().contains("held by process"),
        "{}",
        run.output()
    );
    assert_eq!(
        fs::read_to_string(&order).unwrap(),
        "",
        "cargo не запускался"
    );
}
