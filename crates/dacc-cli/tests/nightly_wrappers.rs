//! Обёртки ночного яруса (решение 83, работа w-nightly-quality): `tools/nightly/mutants`
//! и `tools/nightly/coverage` — POSIX sh. Сценарии идут с поддельным `cargo` и `rustc` в
//! PATH, поэтому проходят на машине без cargo-mutants, cargo-llvm-cov и компонента
//! llvm-tools-preview: выбор шарда, разбор кодов выхода cargo-mutants, снятие
//! CARGO_TARGET_DIR, каталог результата, отказ покрытия без компонента (обёртка
//! покрытия — в `nightly_coverage`).
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 8 мест на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 12 мест на 2026-12-15")]
#![expect(clippy::integer_division, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::needless_raw_string_hashes,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

mod nightly_coverage;
mod nightly_support;

use nightly_support::{last_line, Case, COVERAGE, MUTANTS};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const DACC_TOML: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dacc.toml");

fn days_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("часы")
        .as_secs()
        / 86_400
}

#[test]
fn shard_of_the_night_is_days_since_epoch_mod_n() {
    let case = Case::new("shard-day");
    let before = days_now();
    let (code, _, _) = case.run(MUTANTS, &["7"], &[]);
    let after = days_now();
    assert_eq!(code, 0);
    let argv = case.argv("mutants").expect("cargo mutants не вызван");
    let shard = argv.iter().position(|a| a == "--shard").expect("--shard") + 1;
    // Полночь между двумя чтениями часов даёт два допустимых шарда.
    let allowed = [format!("{}/7", before % 7), format!("{}/7", after % 7)];
    assert!(allowed.contains(&argv[shard]), "{argv:?} не из {allowed:?}");
}

#[test]
fn shard_given_as_second_argument_wins_and_command_is_the_decided_one() {
    let case = Case::new("shard-given");
    let (code, stdout, _) = case.run(MUTANTS, &["5", "3"], &[]);
    assert_eq!(code, 0);
    assert!(stdout.contains("shard 3/5"), "{stdout}");
    let argv = case.argv("mutants").expect("cargo mutants не вызван");
    assert_eq!(argv[0], "mutants");
    for word in [
        "--workspace",
        "--test-tool",
        "nextest",
        "--sharding",
        "round-robin",
        "--shard",
        "3/5",
    ] {
        assert!(argv.iter().any(|a| a == word), "нет {word} в {argv:?}");
    }
}

#[test]
fn mutants_run_in_the_nextest_profile_mutants_after_the_double_dash() {
    let case = Case::new("profile-mutants");
    let (code, _, _) = case.run(MUTANTS, &["5", "3"], &[]);
    assert_eq!(code, 0);
    let argv = case.argv("mutants").expect("cargo mutants не вызван");
    // Слова после `--` cargo-mutants отдаёт `cargo nextest run` (проба с подставным
    // cargo-nextest, 2026-12-15): профиль идёт хвостом, после всех опций cargo-mutants.
    let tail = argv.len() - 3;
    assert_eq!(&argv[tail..], ["--", "--profile", "mutants"], "{argv:?}");
}

/// Тело таблицы `[<name>]` файла настройки nextest: строки до следующей таблицы.
fn nextest_table(text: &str, name: &str) -> Option<String> {
    let head = format!("[{name}]");
    let mut lines = text.lines().skip_while(|l| l.trim() != head);
    lines.next()?;
    let body: Vec<&str> = lines
        .take_while(|l| !l.trim_start().starts_with('['))
        .collect();
    Some(body.join("\n"))
}

#[test]
fn nextest_profile_default_is_bare_and_mutants_leaves_out_the_e2e_binaries() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.config/nextest.toml");
    let text = fs::read_to_string(path).expect(".config/nextest.toml");
    let code: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    // Калитка ведёт себя как без файла: профиль default не настроен вовсе.
    assert!(
        nextest_table(&code, "profile.default").is_none_or(|b| b.trim().is_empty()),
        "профиль default настроен: {code}"
    );
    assert!(
        !code.contains("[profile.default"),
        "под-таблица профиля default: {code}"
    );
    let mutants = nextest_table(&code, "profile.mutants").expect("нет профиля mutants");
    let filter = mutants
        .lines()
        .find(|l| l.trim_start().starts_with("default-filter"))
        .expect("у профиля mutants нет default-filter");
    assert!(filter.contains("not ("), "{filter}");
    for binary in ["init_e2e", "toil_landing_e2e", "tool_tree_compat_e2e"] {
        assert!(
            filter.contains(&format!("binary_id(=dacc-cli::{binary})")),
            "{binary} не исключён: {filter}"
        );
    }
    // Исключены ровно три бинаря: больше названий — меньше мутантов, убитых тестами.
    assert_eq!(filter.matches("binary_id(").count(), 3, "{filter}");
}

/// Обёртка мутантов без `DACC_NIGHTLY_OUT` и с `CARGO_TARGET_DIR` калитки или без него.
fn run_default_out(case: &Case, target: Option<&Path>) -> (i32, String) {
    let mut command = case.command(MUTANTS, &["5", "3"], &[]);
    command
        .env_remove("DACC_NIGHTLY_OUT")
        .env_remove("CARGO_TARGET_DIR");
    if let Some(target) = target {
        command.env("CARGO_TARGET_DIR", target);
    }
    let output = command.output().expect("обёртка не запущена");
    (
        output.status.code().expect("обёртка убита сигналом"),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

#[test]
fn the_result_goes_to_the_build_directory_of_the_gate_and_not_into_the_tree() {
    let case = Case::new("out-default");
    let target = case.dir.join("gate-target");
    let (code, stdout) = run_default_out(&case, Some(&target));
    assert_eq!(code, 0, "{stdout}");
    let want = target.join("nightly-mutants");
    assert!(want.join("mutants.out/caught.txt").exists(), "{stdout}");
    let argv = case.argv("mutants").expect("cargo mutants не вызван");
    let out = argv.iter().position(|a| a == "--output").expect("--output") + 1;
    assert_eq!(Path::new(&argv[out]), want);
    assert_eq!(
        case.target(),
        "unset",
        "CARGO_TARGET_DIR дошёл до cargo mutants"
    );
    assert!(
        !case.tree().join("mutants.out").exists(),
        "результат лёг в дерево"
    );
}

#[test]
fn without_a_build_directory_the_result_goes_to_target_of_the_tree() {
    let case = Case::new("out-no-target");
    let (code, stdout) = run_default_out(&case, None);
    assert_eq!(code, 0, "{stdout}");
    assert!(case
        .tree()
        .join("target/nightly-mutants/mutants.out/caught.txt")
        .exists());
}

#[test]
fn the_variable_of_the_result_directory_wins_over_the_default() {
    let case = Case::new("out-given");
    let (code, stdout, _) = case.run(MUTANTS, &["5", "3"], &[]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        case.dir.join("out/mutants.out/caught.txt").exists(),
        "{stdout}"
    );
}

#[test]
fn bad_shard_arguments_are_refused_with_usage_before_cargo_runs() {
    for (name, args) in [
        ("none", &[][..]),
        ("zero", &["0"][..]),
        ("zeros", &["00"][..]),
        ("leading-zero", &["010"][..]),
        ("leading-zero-eight", &["08"][..]),
        ("word", &["many"][..]),
        ("negative", &["-3"][..]),
        ("k-equal-n", &["4", "4"][..]),
        ("k-word", &["4", "x"][..]),
        ("k-leading-zero", &["40", "07"][..]),
        ("k-zeros", &["40", "00"][..]),
    ] {
        let case = Case::new(&format!("bad-{name}"));
        let (code, _, stderr) = case.run(MUTANTS, args, &[]);
        assert_eq!(code, 64, "{name}: {stderr}");
        assert!(
            stderr.contains("usage:"),
            "{name}: нет строки usage: {stderr}"
        );
        assert!(case.argv("mutants").is_none(), "{name}: cargo вызван");
    }
    let case = Case::new("good-zero-k");
    let (code, stdout, _) = case.run(MUTANTS, &["40", "0"], &[]);
    assert_eq!(code, 0, "k = 0 допустим: {stdout}");
}

#[test]
fn a_date_that_prints_no_number_is_refused_in_one_line_unless_the_shard_is_given() {
    let case = Case::new("date-not-posix");
    // date без +%s (не GNU) печатает формат как есть.
    case.fake("date", "#!/bin/sh\necho \"$1\"\n");
    let (code, _, stderr) = case.run(MUTANTS, &["7"], &[]);
    assert_eq!(code, 64, "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(
        stderr.contains("date +%s did not print a number"),
        "{stderr}"
    );
    assert!(case.argv("mutants").is_none(), "cargo вызван");
    let (code, stdout, _) = case.run(MUTANTS, &["7", "2"], &[]);
    assert_eq!(code, 0, "шард задан, date не нужен: {stdout}");
}

#[test]
fn exit_codes_0_2_3_are_a_measurement_with_the_numbers_on_the_last_line() {
    for code in ["0", "2", "3"] {
        let case = Case::new(&format!("code-{code}"));
        let env = [
            ("FAKE_CODE", code),
            ("FAKE_CAUGHT", "6"),
            ("FAKE_MISSED", "2"),
            ("FAKE_TIMEOUT", "1"),
        ];
        let (exit, stdout, _) = case.run(MUTANTS, &["1000", "0"], &env);
        assert_eq!(exit, 0, "код {code} должен быть замером: {stdout}");
        let want = format!(
            "mutants: shard 0/1000: caught 6, missed 2, timeout 1, unviable 0 (cargo-mutants exit {code})"
        );
        assert_eq!(last_line(&stdout), want);
    }
}

#[test]
fn unviable_mutants_are_counted() {
    let case = Case::new("unviable");
    let env = [("FAKE_CAUGHT", "1"), ("FAKE_UNVIABLE", "4")];
    let (exit, stdout, _) = case.run(MUTANTS, &["9", "8"], &env);
    assert_eq!(exit, 0);
    assert!(last_line(&stdout).contains("unviable 4"), "{stdout}");
}

#[test]
fn exit_codes_1_4_70_and_others_fail_the_step_with_the_same_code() {
    for code in [1, 4, 5, 6, 70] {
        let case = Case::new(&format!("fail-{code}"));
        let (exit, stdout, _) = case.run(MUTANTS, &["8", "1"], &[("FAKE_CODE", &code.to_string())]);
        assert_eq!(exit, code, "{stdout}");
        let line = last_line(&stdout);
        assert!(
            line.contains("FAILED") && line.contains(&format!("exit {code}")),
            "{line}"
        );
        assert!(!line.contains("caught"), "провал назвал числа: {line}");
    }
}

#[test]
fn mutants_run_without_the_target_directory_of_the_gate() {
    let case = Case::new("target-mutants");
    let (exit, _, _) = case.run(MUTANTS, &["8", "1"], &[]);
    assert_eq!(exit, 0);
    assert_eq!(
        case.target(),
        "unset",
        "CARGO_TARGET_DIR дошёл до cargo mutants"
    );
}

#[test]
fn version_is_the_version_of_the_cargo_subcommand() {
    for (wrapper, want) in [(MUTANTS, "cargo-mutants"), (COVERAGE, "cargo-llvm-cov")] {
        let case = Case::new("version");
        let (exit, stdout, _) = case.run(wrapper, &["--version"], &[]);
        assert_eq!(exit, 0);
        assert!(stdout.starts_with(want), "{stdout}");
    }
}

#[test]
fn project_steps_name_wrappers_that_exist_and_run() {
    let text = fs::read_to_string(DACC_TOML).expect("dacc.toml");
    let mut seen = 0;
    for line in text
        .lines()
        .filter(|l| l.starts_with("step_") && l.contains("_command"))
    {
        let command = line.split('"').nth(1).expect("команда в кавычках");
        let program = command.split_whitespace().next().expect("программа");
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(program);
        let mode = fs::metadata(&path)
            .unwrap_or_else(|_| panic!("нет {program}"))
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "{program} не исполняемый");
        let head = fs::read_to_string(&path).expect("обёртка");
        assert!(head.starts_with("#!/bin/sh\n"), "{program}: не POSIX sh");
        seen += 1;
    }
    assert_eq!(seen, 2, "ожидались шаги cov и mutants");
}
