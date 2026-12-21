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
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

mod nightly_coverage;
mod nightly_support;

use nightly_support::{
    last_line, package_name, test_binaries, workspace_members, Case, COVERAGE, MUTANTS,
};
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

#[test]
fn mutants_run_without_the_clippy_wrapper_of_the_tree() {
    let case = Case::new("no-wrapper");
    // Копия дерева у cargo-mutants несёт .cargo/config.toml с обёрткой clippy-driver; пустая
    // переменная перекрывает файл, иначе мутанты с неиспользованными параметрами становятся
    // unviable (pedantic deny), а не missed.
    let (code, _, _) = case.run(
        MUTANTS,
        &["5", "3"],
        &[("RUSTC_WORKSPACE_WRAPPER", "clippy-driver")],
    );
    assert_eq!(code, 0);
    assert!(case.argv("mutants").is_some(), "cargo mutants не вызван");
    assert_eq!(case.wrapper(), "", "обёртка дошла до cargo mutants");
}

/// Таблицы файла настройки nextest без комментариев: заголовок (`[a]` или `[[a]]`) и тело.
fn nextest_tables() -> Vec<(String, String)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.config/nextest.toml");
    let text = fs::read_to_string(path).expect(".config/nextest.toml");
    let mut tables: Vec<(String, String)> = Vec::new();
    for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
        if line.trim_start().starts_with('[') {
            tables.push((line.trim().to_owned(), String::new()));
        } else if let Some((_, body)) = tables.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    tables
}

/// Значение строки `key = ...` тела таблицы: всё после знака равенства.
fn nextest_value<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    let line = body.lines().find(|l| l.trim_start().starts_with(key))?;
    Some(line.split_once('=')?.1.trim())
}

/// Бинари из `binary_id(=<крейт>::<бинарь>)` фильтра.
fn filter_binaries(filter: &str) -> Vec<&str> {
    filter
        .split("binary_id(=")
        .skip(1)
        .filter_map(|part| part.split(')').next())
        .collect()
}

/// Тяжёлые бинари (сумма времени по бинарю от 40 с, разведка 2026-12-15), которые профиль
/// fast исключает с яруса коммита, кроме dacc-derive::attack_messages: иначе крейт остался бы
/// без тестов на коммите.
const HEAVY: [&str; 20] = [
    "dacc-cli::init_e2e",
    "dacc-cli::toil_landing_e2e",
    "dacc-cli::tool_tree_compat_e2e",
    "dacc-cli::grant_landed_oracle",
    "dacc-cli::grant_landed_by_work",
    "dacc-cli::grant_landed_by_merge",
    "dacc-cli::grant_landed_by_ritual",
    "dacc-cli::grant_landed_oracle_merges",
    "dacc-cli::merge_attributes_grants",
    "dacc-cli::review_through",
    "dacc-cli::review_through_merge",
    "dacc-cli::admission_bootstrap",
    "dacc-cli::work_range_checks",
    "dacc-scan::limitation_accepted_build",
    "dacc-scan::graph_acyclic",
    "dacc-scan::limitation_ratchet_build",
    "dacc-scan::graph_lints_inherited",
    "dacc-scan::graph_build_scripts",
    "dacc-scan::intake_outcomes",
    "dacc-rules-macro::check_crate",
];

#[test]
fn nextest_profile_default_has_no_filter_and_mutants_leaves_out_the_e2e_binaries() {
    let tables = nextest_tables();
    // Калитка и tools/agent/test гоняют все тесты: у default фильтра нет ни в профиле, ни в
    // переопределениях (там только порядок, `priority`).
    for (head, body) in &tables {
        if head.contains("profile.default") {
            assert!(!body.contains("default-filter"), "{head}: {body}");
        }
    }
    let table = |name: &str| {
        let head = format!("[{name}]");
        tables
            .iter()
            .find(|(h, _)| *h == head)
            .expect(name)
            .1
            .clone()
    };
    let mutants = table("profile.mutants");
    let filter = nextest_value(&mutants, "default-filter").expect("у mutants нет default-filter");
    assert!(filter.contains("not ("), "{filter}");
    // Исключены ровно три бинаря: больше названий — меньше мутантов, убитых тестами.
    assert_eq!(
        filter_binaries(filter),
        [
            "dacc-cli::init_e2e",
            "dacc-cli::toil_landing_e2e",
            "dacc-cli::tool_tree_compat_e2e"
        ]
    );
}

#[test]
fn nextest_profile_default_starts_the_heavy_binaries_first() {
    let tables = nextest_tables();
    let mut priority_of: Vec<(&str, i32)> = Vec::new();
    for (head, body) in &tables {
        if head != "[[profile.default.overrides]]" {
            continue;
        }
        let filter = nextest_value(body, "filter").expect("у переопределения нет filter");
        let priority: i32 = nextest_value(body, "priority")
            .expect("у переопределения нет priority")
            .parse()
            .expect("priority — число");
        assert!((1..=100).contains(&priority), "{priority}");
        for binary in filter_binaries(filter) {
            priority_of.push((binary, priority));
        }
    }
    let of = |binary: &str| {
        priority_of
            .iter()
            .find(|(b, _)| *b == binary)
            .unwrap_or_else(|| panic!("у {binary} нет priority в default: {priority_of:?}"))
            .1
    };
    // Каждый тяжёлый бинарь получает приоритет, самые долгие (три e2e) — старше остальных.
    for binary in HEAVY {
        assert!(of(binary) > 0, "{binary}");
    }
    let e2e = ["init_e2e", "toil_landing_e2e", "tool_tree_compat_e2e"]
        .map(|b| of(&format!("dacc-cli::{b}")));
    let rest = HEAVY[3..]
        .iter()
        .map(|binary| of(binary))
        .max()
        .expect("есть бинари");
    assert!(e2e.iter().all(|p| *p > rest), "{e2e:?} против {rest}");
    assert!(of("dacc-cli::grant_landed_oracle") > of("dacc-cli::work_range_checks"));
}

#[test]
fn nextest_profile_fast_leaves_out_the_heavy_binaries_and_keeps_every_crate() {
    let tables = nextest_tables();
    let (_, fast) = tables
        .iter()
        .find(|(h, _)| h == "[profile.fast]")
        .expect("нет профиля fast");
    let filter = nextest_value(fast, "default-filter").expect("у fast нет default-filter");
    assert!(filter.starts_with("'not ("), "{filter}");
    let excluded = filter_binaries(filter);
    for binary in HEAVY {
        assert!(excluded.contains(&binary), "{binary} не исключён: {filter}");
    }
    assert_eq!(
        excluded.len(),
        HEAVY.len(),
        "лишний бинарь в исключении: {excluded:?}"
    );
    // Член, у которого исключены все тестовые бинари, остался бы без тестов на коммите. Члены —
    // из `members` корневого Cargo.toml (включая `doc` и примеры вне `crates/`: у них исключений
    // нет, и проверка их не касается), имя пакета — из Cargo.toml члена, а не из имени каталога.
    for member in workspace_members() {
        let name = package_name(&member);
        let prefix = format!("{name}::");
        let left_out = excluded.iter().filter(|b| b.starts_with(&prefix)).count();
        if left_out > 0 {
            let all = test_binaries(&member);
            assert!(
                all > left_out,
                "у {name} не осталось тестовых бинарей в профиле fast: {all} всего, {left_out} исключено"
            );
        }
    }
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
        // Шаги проекта без обёртки (`transitive`: `cargo metadata`, работа
        // w-transitive-deps-baseline) обёрткой не обязаны быть.
        if !program.starts_with("tools/nightly/") {
            continue;
        }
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
