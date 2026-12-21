//! Отказ шага калитки показывает digest ридера (решение 71, работа
//! w-gate-diag): шаги, запускающие rustc, получают `--message-format=json`, а
//! при отказе калитка печатает код, главный спан и заголовок каждой различной
//! ошибки, упавшие тесты по именам и путь к полному журналу — вместо первых
//! сорока строк с ошибками и хвоста, где каскад производных вытеснял корень.
//! Журнал без структуры cargo (`cargo fmt --check`) по-прежнему показывается
//! окном строк. Каждый сценарий гоняет настоящую калитку на пробном крейте.
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};
use std::fs;

/// Пробный крейт с заданной библиотекой: калитка идёт без команды проекта,
/// шаги fmt, clippy, тесты и документация — настоящие.
fn probe(name: &str, lib: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", lib);
    repo
}

/// Путь журнала из строки `source: <путь>` digest.
fn source_of(run: &Run) -> String {
    run.stdout
        .lines()
        .find_map(|line| line.strip_prefix("source: "))
        .unwrap_or_else(|| panic!("в выводе нет строки source:\n{}", run.output()))
        .to_owned()
}

#[test]
fn a_failing_clippy_step_shows_each_distinct_error_once_without_the_cascade() {
    let repo = probe(
        "gate-diag-clippy",
        "pub fn first() -> u32 {\n    \"one\"\n}\n\npub fn second() -> u32 {\n    \"two\"\n}\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    // Две ошибки с одним кодом и текстом в разных местах — одна строка с числом
    // и первым местом (работа w-access-budgets); прежде каждое место шло своей
    // строкой, и ответ был равен журналу.
    let folded = "error[E0308] mismatched types (×4, at src/lib.rs:2:5, src/lib.rs:6:5)";
    assert!(run.stdout.contains(folded), "{folded}\n{}", run.output());
    assert_eq!(
        run.stdout.matches("error[E0308]").count(),
        1,
        "{}",
        run.output()
    );
    // Итог cargo и «build failed, waiting…» — производные: окно показало бы
    // их хвостом, digest сворачивает в число подавленного.
    for cascade in [
        "could not compile",
        "aborting due to",
        "waiting for other jobs",
    ] {
        assert!(
            !run.stdout.contains(cascade),
            "{cascade} в выводе:\n{}",
            run.output()
        );
    }
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: cargo clippy -D warnings"),
        "{}",
        run.output()
    );
    // Шаг clippy о тестах молчит: «passed 0, ignored 0» было бы ложным словом.
    assert!(!run.stdout.contains("passed 0"), "{}", run.output());
    // Журнал шага — структурный: ридер читает именно его.
    let log = fs::read_to_string(source_of(&run)).expect("журнал шага");
    assert!(log.contains("\"reason\":\"compiler-message\""), "{log}");
}

#[test]
fn a_failing_test_step_names_the_test_and_its_panic_place() {
    let repo = probe(
        "gate-diag-test",
        "pub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn boom() {\n        assert_eq!(super::add(2, 2), 5);\n    }\n}\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("failed probe tests::boom at src/lib.rs:9:9"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: cargo nextest run --all-targets"),
        "{}",
        run.output()
    );
    // Итог cargo «1 target failed:» — производная, а не вторая ошибка.
    assert!(!run.stdout.contains("target failed"), "{}", run.output());
    let log = fs::read_to_string(source_of(&run)).expect("журнал шага");
    assert!(log.contains("\"reason\":\"compiler-artifact\""), "{log}");
}

#[test]
fn a_failing_doc_step_shows_the_rustdoc_error_structurally() {
    let repo = probe(
        "gate-diag-doc",
        "/// Ссылка в никуда: [`NoSuchItem`].\npub fn first() {}\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("unresolved link to `NoSuchItem`")
            && run.stdout.contains("src/lib.rs:1"),
        "{}",
        run.output()
    );
    assert!(
        !run.stdout.contains("could not document"),
        "{}",
        run.output()
    );
    let log = fs::read_to_string(source_of(&run)).expect("журнал шага");
    assert!(log.contains("\"reason\":\"compiler-message\""), "{log}");
}

#[test]
fn a_log_the_reader_does_not_know_keeps_the_window() {
    let repo = probe("gate-diag-fmt", "pub fn a()->u32{1}\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    // `cargo fmt --check` печатает «Diff in …», в нём нет структуры cargo: digest
    // нечего показать, остаётся окно строк и путь к полному журналу.
    assert!(run.stdout.contains("Diff in "), "{}", run.output());
    assert!(run.stdout.contains("full output: "), "{}", run.output());
    assert!(!run.stdout.contains("\nsource: "), "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: cargo fmt --check"),
        "{}",
        run.output()
    );
}

#[test]
fn every_rustc_step_of_the_full_tier_writes_a_structural_log_and_attacks_stay_text() {
    let repo = probe("gate-diag-logs", "pub fn first() -> u32 {\n    1\n}\n");
    let run = repo.tool(&["gate", "--full"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let log = |name: &str| {
        fs::read_to_string(repo.path(&format!("target/gate-tree/{name}.log")))
            .unwrap_or_else(|error| panic!("{name}.log: {error}"))
    };
    // Шаги, запускающие rustc, получили --message-format=json (решение 71).
    for name in ["clippy", "test", "doc", "msrv-check"] {
        assert!(
            log(name).contains("\"reason\":\"compiler-artifact\""),
            "{name}.log не структурный"
        );
    }
    // Журналы атак калитка считает по строкам libtest — они остаются текстом.
    for name in ["attacks", "msrv-attacks"] {
        assert!(
            !log(name).contains("\"reason\":"),
            "{name}.log стал структурным: счёт атак читает строки"
        );
    }
}

/// Пробный крейт со сборочным скриптом.
fn with_build_script(name: &str, script: &str) -> TempRepo {
    let repo = probe(name, "pub fn first() -> u32 {\n    1\n}\n");
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.99.1\"\nlicense = \"MIT\"\nbuild = \"build.rs\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[workspace]\n",
    );
    repo.write("build.rs", script);
    repo
}

#[test]
fn a_build_script_panic_keeps_its_cause_next_to_the_digest() {
    let repo = with_build_script(
        "gate-diag-build-rs",
        "fn main() {\n    panic!(\"build script refuses: missing FOO_SDK\");\n}\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    // Корень без спана: digest называет его, а причину — текст паники — несёт
    // хвост журнала вне структурных сообщений.
    assert!(
        run.stdout.contains("failed to run custom build command"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout.contains("build script refuses: missing FOO_SDK"),
        "{}",
        run.output()
    );
}

#[test]
fn a_test_binary_that_overflows_its_stack_keeps_its_cause() {
    let repo = probe(
        "gate-diag-overflow",
        "pub fn depth(n: u64) -> u64 {\n    let pad = [0u8; 4096];\n    std::hint::black_box(&pad);\n    if n == u64::MAX {\n        0\n    } else {\n        depth(n + 1) + 1\n    }\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn overflow() {\n        assert_eq!(super::depth(0), 0);\n    }\n}\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("has overflowed its stack"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: cargo nextest run --all-targets"),
        "{}",
        run.output()
    );
}

#[test]
fn a_failing_attack_keeps_the_line_naming_the_expected_code() {
    let repo = TempRepo::new("gate-diag-attack");
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    // Атака ждёт E0080, а код падает с E0308: ради строки «Some expected error
    // codes were not found» окно и осталось у шагов атак.
    repo.write(
        "src/lib.rs",
        "/// ```compile_fail,E0080\n/// let _: u8 = \"x\";\n/// ```\npub struct A;\n",
    );
    repo.write(
        "dacc.toml",
        "gate_command = \"true\"\ndoctest_floor = \"1\"\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout
            .contains("Some expected error codes were not found"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("full output: "), "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: attacks"),
        "{}",
        run.output()
    );
}

#[test]
fn a_failing_project_command_keeps_its_own_lines() {
    let repo = TempRepo::new("gate-diag-project");
    repo.write(
        "check.sh",
        "echo 'error: integration suite failed'\necho '  database: connection refused at 127.0.0.1:5432'\necho '  hint: start postgres'\nexit 1\n",
    );
    repo.write("dacc.toml", "gate_command = \"sh check.sh\"\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    // Команда проекта не меняется: её строки с отступом не сворачиваются в
    // заголовок «error[-] …», хотя журнал и начинается со строки «error:».
    for line in [
        "  database: connection refused at 127.0.0.1:5432",
        "  hint: start postgres",
    ] {
        assert!(run.stdout.contains(line), "{line}\n{}", run.output());
    }
    assert!(run.stdout.contains("full output: "), "{}", run.output());
}

/// Крейт документов журнала: калитка журнала сворачивает его проверкой cargo.
fn doc_crate(repo: &TempRepo, lib: &str) {
    repo.write(
        "doc/Cargo.toml",
        "[package]\nname = \"docprobe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n\n[workspace]\n",
    );
    repo.write("doc/lib.rs", lib);
    repo.write(
        "doc/Cargo.lock",
        "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"docprobe\"\nversion = \"0.1.0\"\n",
    );
    repo.write("rust-toolchain.toml", "[toolchain]\nchannel = \"1.99.1\"\n");
}

#[test]
fn the_journal_check_step_writes_a_structural_log_and_shows_its_digest() {
    let repo = TempRepo::new("gate-diag-journal");
    doc_crate(&repo, "//! Doc probe.\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "крейт документов"]);
    let run = repo.tool(&["gate", "--journal-only"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let log = fs::read_to_string(repo.path("target/gate-tree/journal-check.log")).expect("журнал");
    assert!(log.contains("\"reason\":\"compiler-artifact\""), "{log}");

    doc_crate(&repo, "//! Doc probe.\npub fn broken( {\n");
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "сломанный крейт документов",
    ]);
    let run = repo.tool(&["gate", "--journal-only"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stdout.contains("unclosed delimiter") && run.stdout.contains("source: "),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: journal fold: cargo check doc"),
        "{}",
        run.output()
    );
}

#[test]
fn a_linker_error_keeps_the_note_that_names_the_missing_library() {
    let repo = probe(
        "gate-diag-linker",
        "#[cfg(test)]\nmod tests {\n    #[link(name = \"dacc_no_such_lib\")]\n    extern \"C\" {\n        fn missing();\n    }\n\n    #[test]\n    fn links() {\n        unsafe { missing() };\n    }\n}\n",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    // Ошибка линковки без спана: заголовок «linking with `cc` failed» ничего не
    // говорит, причина лежит в «= note:» внутри rendered сообщения cargo. Строка
    // команды `cc` тоже содержит имя библиотеки, поэтому ищется строка без неё.
    assert!(
        run.stdout
            .contains("errors without a span, as the compiler rendered them:"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .lines()
            .any(|line| line.contains("dacc_no_such_lib") && !line.contains("\"cc\"")),
        "{}",
        run.output()
    );
}

#[test]
fn a_project_command_that_prints_cargo_json_shows_it_untouched() {
    let repo = TempRepo::new("gate-diag-project-json");
    repo.write(
        "check.sh",
        "echo '{\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"rendered\":\"error: custom\\\\n\"}}'\nexit 1\n",
    );
    repo.write("dacc.toml", "gate_command = \"sh check.sh\"\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    // Журнал команды проекта — её слова: окно не выбрасывает строку, похожую на
    // сообщение cargo.
    assert!(
        run.stdout.contains("{\"reason\":\"compiler-message\""),
        "{}",
        run.output()
    );
}
