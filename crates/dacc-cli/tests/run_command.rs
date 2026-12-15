//! Команда `cargo dacc run <глагол> [аргументы cargo]` (решение 73, работа
//! w-dacc-run): один вызов запускает cargo без оболочки, пишет полный журнал в
//! каталог сборки и печатает digest тем же кодом, что и отказ калитки, и путь к
//! журналу. Код выхода решает cargo: 0 — успех, 1 — провал, 2 — отказ запуска.
//! Каждый сценарий гоняет настоящий cargo на пробном крейте.
#![expect(clippy::map_unwrap_or, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;

use common::{tool_at, Run, TempRepo};
use std::fs;
use std::path::{Path, PathBuf};

/// Пробный крейт с заданной библиотекой.
fn probe(name: &str, lib: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", lib);
    repo.write(".gitignore", "target/\n");
    repo
}

fn invoke(repo: &TempRepo, args: &[&str]) -> Run {
    tool_at(&repo.root, args, &[])
}

/// Путь журнала из строки `source: <путь>`.
fn source_of(run: &Run) -> PathBuf {
    run.stdout
        .lines()
        .find_map(|line| line.strip_prefix("source: "))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("в выводе нет строки source:\n{}", run.output()))
}

const TESTED: &str = "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn adds() {\n        assert_eq!(super::add(2, 2), 4);\n    }\n\n    #[test]\n    fn adds_again() {\n        assert_eq!(super::add(1, 1), 2);\n    }\n\n    #[test]\n    #[ignore]\n    fn slow() {}\n}\n";

const BOOM: &str = "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn boom() {\n        assert_eq!(super::add(2, 2), 5);\n    }\n}\n";

#[test]
fn a_passing_test_run_counts_the_tests_and_keeps_the_full_log() {
    let repo = probe("run-test-ok", TESTED);
    let run = invoke(&repo, &["run", "test"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("passed 2, ignored 1, suppressed "),
        "{}",
        run.output()
    );
    assert_eq!(run.verdict(), "RUN OK test", "{}", run.output());
    // Журнал лежит в каталоге сборки, имя — глагол, миллисекунды и pid.
    let log = source_of(&run);
    let dir = repo.path("target/dacc-run");
    assert_eq!(log.parent(), Some(dir.as_path()), "{}", log.display());
    let name = log.file_name().and_then(|name| name.to_str()).unwrap_or("");
    let parts: Vec<&str> = name
        .strip_suffix(".log")
        .unwrap_or("")
        .splitn(3, '-')
        .collect();
    assert_eq!(parts.len(), 3, "{name}");
    assert_eq!(parts[0], "test", "{name}");
    assert!(parts[1].parse::<u128>().is_ok(), "{name}");
    assert!(parts[2].parse::<u32>().is_ok(), "{name}");
    // Полный вывод: JSON cargo со stdout, статусы cargo со stderr, строки libtest.
    let text = fs::read_to_string(&log).expect("журнал");
    assert!(text.contains("\"reason\":\"compiler-artifact\""), "{text}");
    assert!(text.contains("\"reason\":\"build-finished\""), "{text}");
    assert!(
        text.contains("Finished"),
        "stderr cargo не в журнале:\n{text}"
    );
    assert!(text.contains("Running unittests"), "{text}");
    assert!(text.contains("test tests::adds ... ok"), "{text}");
    assert!(text.contains("test tests::slow ... ignored"), "{text}");
}

#[test]
fn a_failing_test_is_named_with_its_panic_place_and_exits_one() {
    let repo = probe("run-test-failed", BOOM);
    let run = invoke(&repo, &["run", "test"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("failed tests::boom at src/lib.rs:9:9"),
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "RUN FAILED test (cargo code 101)",
        "{}",
        run.output()
    );
    // Журнал назван и существует; итог cargo — производная, а не вторая ошибка.
    assert!(source_of(&run).is_file(), "{}", run.output());
    assert!(!run.stdout.contains("target failed"), "{}", run.output());
}

#[test]
fn a_compile_error_names_its_code_and_place_without_a_claim_about_tests() {
    let repo = probe(
        "run-compile-error",
        "pub fn first() -> u32 {\n    \"one\"\n}\n",
    );
    let run = invoke(&repo, &["run", "check"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("error[E0308] src/lib.rs:2 mismatched types"),
        "{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "RUN FAILED check (cargo code 101)",
        "{}",
        run.output()
    );
    // Каскад cargo свёрнут; о тестах глагол без тестов не говорит ничего.
    assert!(
        !run.stdout.contains("could not compile"),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("passed"), "{}", run.output());
    assert!(source_of(&run).is_file(), "{}", run.output());
}

#[test]
fn clippy_gets_the_flags_after_the_double_dash_and_the_json_before_them() {
    let repo = probe("run-clippy", "pub fn one() -> u32 {\n    return 1;\n}\n");
    // Без -D warnings это предупреждение: успех, и оно названо кодом.
    let warned = invoke(&repo, &["run", "clippy", "--all-targets"]);
    assert_eq!(warned.code, 0, "{}", warned.output());
    assert!(
        warned.stdout.contains(
            "warning[clippy::needless_return] unneeded `return` statement (×2, at src/lib.rs:2:5)"
        ),
        "{}",
        warned.output()
    );
    assert_eq!(warned.verdict(), "RUN OK clippy", "{}", warned.output());
    // С флагом после `--` оно ошибка: флаг дошёл до clippy, а JSON встал до `--`.
    let denied = invoke(
        &repo,
        &["run", "clippy", "--all-targets", "--", "-D", "warnings"],
    );
    assert_eq!(denied.code, 1, "{}", denied.output());
    assert!(
        denied.stdout.contains(
            "error[clippy::needless_return] unneeded `return` statement (×2, at src/lib.rs:2:5)"
        ),
        "{}",
        denied.output()
    );
    assert_eq!(
        denied.verdict(),
        "RUN FAILED clippy (cargo code 101)",
        "{}",
        denied.output()
    );
    let text = fs::read_to_string(source_of(&denied)).expect("журнал");
    assert!(text.contains("\"reason\":\"compiler-message\""), "{text}");
}

#[test]
fn test_arguments_after_the_double_dash_reach_the_test_binary() {
    let repo = probe("run-test-args", TESTED);
    // `--format terse` — флаг libtest, а не нашей команды: он не должен ни
    // включить машинный вывод, ни исчезнуть.
    let run = invoke(&repo, &["run", "test", "--", "--format", "terse"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "RUN OK test", "{}", run.output());
    assert!(!run.stdout.contains("dacc-outcome"), "{}", run.output());
    let text = fs::read_to_string(source_of(&run)).expect("журнал");
    // Терсовый вывод libtest — точки вместо строк `test … ok`.
    assert!(!text.contains("test tests::adds ... ok"), "{text}");
    assert!(
        text.contains("test result: ok. 2 passed; 0 failed; 1 ignored"),
        "{text}"
    );
    // Фильтр до `--` — аргумент cargo test.
    let filtered = invoke(&repo, &["run", "test", "adds_again"]);
    assert_eq!(filtered.code, 0, "{}", filtered.output());
    assert!(
        filtered.stdout.contains("passed 1, ignored 0, suppressed "),
        "{}",
        filtered.output()
    );
}

#[test]
fn verbs_without_tests_make_no_claim_about_them() {
    let repo = probe("run-no-tests", TESTED);
    for verb in ["check", "build", "doc"] {
        let run = invoke(&repo, &["run", verb]);
        assert_eq!(run.code, 0, "{verb}: {}", run.output());
        assert_eq!(run.verdict(), format!("RUN OK {verb}"), "{}", run.output());
        assert!(
            run.stdout.contains("suppressed "),
            "{verb}: {}",
            run.output()
        );
        assert!(!run.stdout.contains("passed"), "{verb}: {}", run.output());
        assert!(!run.stdout.contains("ignored"), "{verb}: {}", run.output());
        assert!(source_of(&run).is_file(), "{verb}: {}", run.output());
    }
}

#[test]
fn a_tree_without_registry_and_git_runs_and_gains_only_the_build_directory() {
    let repo = TempRepo::new("run-plain");
    let plain = repo.beside("plain");
    fs::create_dir_all(plain.join("src")).expect("каталог пробы");
    for (path, text) in common::minimal_crate_files() {
        // Ни реестра, ни dacc.toml: только то, что нужно cargo.
        if path != "dacc.toml" && path != "deny.toml" {
            fs::write(plain.join(path), text).expect("файл пробы");
        }
    }
    fs::write(plain.join("src/lib.rs"), TESTED).expect("библиотека");
    let run = tool_at(&plain, &["run", "test"], &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "RUN OK test", "{}", run.output());
    assert!(
        source_of(&run).starts_with(plain.join("target")),
        "{}",
        run.output()
    );
    let mut names: Vec<String> = fs::read_dir(&plain)
        .expect("каталог")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Cargo.lock",
            "Cargo.toml",
            "rust-toolchain.toml",
            "src",
            "target"
        ]
    );
}

#[test]
fn a_run_changes_neither_the_registry_journal_nor_the_repository() {
    let repo = probe("run-readonly", TESTED);
    repo.write("doc/journal.toml", "# journal of the probe\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "probe"]);
    let refs = repo.git(&["for-each-ref"]);
    let journal = fs::read(repo.path("doc/journal.toml")).expect("журнал реестра");
    for verb in ["test", "clippy"] {
        let run = invoke(&repo, &["run", verb]);
        assert_eq!(run.code, 0, "{verb}: {}", run.output());
    }
    // Каталог сборки проекта игнорируется; больше в дереве ничего не изменилось.
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(repo.git(&["for-each-ref"]), refs);
    assert_eq!(
        fs::read(repo.path("doc/journal.toml")).expect("журнал реестра"),
        journal
    );
}

#[test]
fn a_cargo_failure_before_any_diagnostic_still_shows_its_reason() {
    let repo = probe("run-resolve-error", "");
    // Манифест для `cargo metadata --no-deps` целый, а разрешение зависимостей
    // без сети падает: cargo умирает, не дойдя до единой диагностики rustc.
    let manifest = fs::read_to_string(repo.path("Cargo.toml")).expect("манифест");
    repo.write(
        "Cargo.toml",
        &manifest.replace("[lib]", "[dependencies]\nserde = \"99.0.0\"\n\n[lib]"),
    );
    let run = invoke(&repo, &["run", "check", "--offline"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("serde"),
        "причины нет:\n{}",
        run.output()
    );
    assert_eq!(
        run.verdict(),
        "RUN FAILED check (cargo code 101)",
        "{}",
        run.output()
    );
    assert!(source_of(&run).is_file(), "{}", run.output());
}

#[test]
fn a_manifest_cargo_cannot_read_is_a_refusal_that_names_the_reason() {
    let repo = probe("run-bad-manifest", "");
    repo.write("Cargo.toml", "garbage = [\n");
    let run = invoke(&repo, &["run", "check"]);
    // Каталог сборки назвать нечем, значит и журнал положить некуда: отказ
    // запуска, а не провал cargo.
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.stdout.contains("run-no-cargo-tree"), "{}", run.output());
    assert!(run.stdout.contains("unclosed array"), "{}", run.output());
    assert!(run.verdict().starts_with("RUN REFUSED"), "{}", run.output());
    assert!(!Path::new(&repo.path("target")).exists());
}

#[test]
fn an_empty_check_is_not_green_the_text_says_no_test_ran() {
    let repo = probe("run-no-test-ran", TESTED);
    // Сборка без запуска, фильтр без совпадений, перечень имён: тест не шёл.
    for args in [
        &["run", "test", "--no-run"][..],
        &["run", "test", "no_such_test_anywhere"],
        &["run", "test", "--", "--list"],
    ] {
        let run = invoke(&repo, args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.output());
        assert_eq!(run.verdict(), "RUN OK test", "{args:?}: {}", run.output());
        assert!(
            run.stdout.contains("no test ran, suppressed "),
            "{args:?}: {}",
            run.output()
        );
        assert!(
            !run.stdout.contains("passed 0"),
            "{args:?}: {}",
            run.output()
        );
    }
    // Контроль: настоящий прогон считает тесты и не говорит «no test ran».
    let ran = invoke(&repo, &["run", "test"]);
    assert_eq!(ran.code, 0, "{}", ran.output());
    assert!(
        ran.stdout.contains("passed 2, ignored 1"),
        "{}",
        ran.output()
    );
    assert!(!ran.stdout.contains("no test ran"), "{}", ran.output());
    // Один игнорированный тест — тоже факт: счётчики на месте.
    let ignored = invoke(&repo, &["run", "test", "slow", "--", "--ignored"]);
    assert_eq!(ignored.code, 0, "{}", ignored.output());
    assert!(
        !ignored.stdout.contains("no test ran"),
        "{}",
        ignored.output()
    );
}

#[test]
fn a_failed_test_run_with_no_test_to_count_still_says_so() {
    // Сборка не удалась: тест не шёл, и об этом сказано, а не «passed 0».
    let repo = probe(
        "run-no-test-ran-failed",
        "pub fn first() -> u32 {\n    \"one\"\n}\n",
    );
    let run = invoke(&repo, &["run", "test"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("no test ran, suppressed "),
        "{}",
        run.output()
    );
    assert!(!run.stdout.contains("passed 0"), "{}", run.output());
}
