//! Обёртки ночного яруса (решение 83, работа w-nightly-quality): `tools/nightly/mutants`
//! и `tools/nightly/coverage` — POSIX sh. Сценарии идут с поддельным `cargo` и `rustc` в
//! PATH, поэтому проходят на машине без cargo-mutants, cargo-llvm-cov и компонента
//! llvm-tools-preview: выбор шарда, разбор кодов выхода cargo-mutants, снятие
//! CARGO_TARGET_DIR, отказ покрытия без компонента.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const MUTANTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/nightly/mutants");
const COVERAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/nightly/coverage");
const DACC_TOML: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dacc.toml");

/// Подставной `cargo`: записывает argv и CARGO_TARGET_DIR в файлы рядом с собой,
/// кладёт в каталог `--output` файлы исходов (число строк — из FAKE_CAUGHT,
/// FAKE_MISSED, FAKE_TIMEOUT, FAKE_UNVIABLE) и выходит с кодом FAKE_CODE; покрытие
/// печатает таблицу с итоговой строкой TOTAL.
const FAKE_CARGO: &str = "#!/bin/sh
here=$(dirname \"$0\")
sub=$1
shift
if [ \"$1\" = --version ]; then
    echo \"cargo-$sub 0.0.0\"
    exit 0
fi
call=$sub
[ \"$sub\" = llvm-cov ] && call=$sub-$1
printf '%s\\n' \"$sub\" \"$@\" > \"$here/argv-$call\"
echo \"${CARGO_TARGET_DIR-unset}\" > \"$here/target\"
lines() {
    i=0
    while [ \"$i\" -lt \"$1\" ]; do
        echo \"m$i\"
        i=$((i + 1))
    done
}
case $sub in
mutants)
    while [ $# -gt 0 ]; do
        [ \"$1\" = --output ] && out=$2
        shift
    done
    mkdir -p \"$out/mutants.out\"
    lines \"${FAKE_CAUGHT:-0}\" > \"$out/mutants.out/caught.txt\"
    lines \"${FAKE_MISSED:-0}\" > \"$out/mutants.out/missed.txt\"
    lines \"${FAKE_TIMEOUT:-0}\" > \"$out/mutants.out/timeout.txt\"
    [ \"${FAKE_UNVIABLE:-0}\" -gt 0 ] && lines \"$FAKE_UNVIABLE\" > \"$out/mutants.out/unviable.txt\"
    exit \"${FAKE_CODE:-0}\"
    ;;
llvm-cov)
    if [ \"$1\" = nextest ]; then
        [ -n \"${FAKE_FAILED:-}\" ] && echo \"        FAIL [   0.5s] (  1/9) $FAKE_FAILED\"
        exit \"${FAKE_CODE:-0}\"
    fi
    if [ -n \"${FAKE_STRAY:-}\" ] && [ -f \"$FAKE_STRAY\" ]; then
        echo \"warning: $FAKE_STRAY: raw profile version mismatch: Profile uses raw profile format version = 10; expected version = 11\"
        echo 'error: no profile can be merged'
        exit 1
    fi
    echo 'Filename   Regions  Missed Regions  Cover  Functions  Missed Functions  Executed  Lines  Missed Lines  Cover  Branches  Missed Branches  Cover'
    echo 'a.rs       10  1  90.00%  5  1  80.00%  20  4  80.00%  0  0  -'
    [ -z \"${FAKE_NO_TOTAL:-}\" ] && echo 'TOTAL      200  50  75.00%  40  8  80.00%  1000  250  75.00%  0  0  -'
    exit 0
    ;;
esac
";

/// Подставной `rustc`: `--print sysroot` называет каталог из FAKE_SYSROOT.
const FAKE_RUSTC: &str = "#!/bin/sh
echo \"$FAKE_SYSROOT\"
";

/// Каталог сценария: подставные программы, дерево с rust-toolchain.toml, результат.
struct Case {
    dir: PathBuf,
}

impl Case {
    fn new(name: &str) -> Case {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("dacc-cli")
            .join(format!("nightly-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for sub in ["bin", "tree", "sysroot"] {
            fs::create_dir_all(dir.join(sub)).expect("каталог сценария");
        }
        for (name, text) in [("cargo", FAKE_CARGO), ("rustc", FAKE_RUSTC)] {
            let path = dir.join("bin").join(name);
            fs::write(&path, text).expect("подставная программа");
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("права");
        }
        fs::write(
            dir.join("tree/rust-toolchain.toml"),
            "[toolchain]\nchannel = \"1.2.3\"\ncomponents = [\"rustfmt\"]\n",
        )
        .expect("rust-toolchain.toml");
        Case { dir }
    }

    /// Дерево проверки: рабочий каталог обёртки.
    fn tree(&self) -> PathBuf {
        self.dir.join("tree")
    }

    /// Запись подставного cargo: argv вызова `<подкоманда>-<первое слово>` (первая строка —
    /// подкоманда) и CARGO_TARGET_DIR последнего вызова.
    fn argv(&self, call: &str) -> Option<Vec<String>> {
        let text = fs::read_to_string(self.dir.join("bin").join(format!("argv-{call}"))).ok()?;
        Some(text.lines().map(str::to_owned).collect())
    }

    fn target(&self) -> String {
        fs::read_to_string(self.dir.join("bin/target"))
            .expect("cargo не вызван")
            .trim()
            .to_owned()
    }

    /// Положить компонент llvm-tools-preview в подставной sysroot.
    fn install_llvm_tools(&self) {
        let bin = self
            .dir
            .join("sysroot/lib/rustlib/x86_64-unknown-linux-gnu/bin");
        fs::create_dir_all(&bin).expect("каталог компонента");
        fs::write(bin.join("llvm-profdata"), "").expect("llvm-profdata");
    }

    /// Обёртка в дереве: PATH с подставными программами впереди, CARGO_TARGET_DIR
    /// калитки задан, результат мутаций — в каталоге сценария.
    fn run(&self, wrapper: &str, args: &[&str], env: &[(&str, &str)]) -> (i32, String, String) {
        let path = format!(
            "{}:{}",
            self.dir.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let output = Command::new(wrapper)
            .args(args)
            .current_dir(self.tree())
            .env("PATH", path)
            .env("CARGO_TARGET_DIR", "/gate/target")
            .env("DACC_NIGHTLY_OUT", self.dir.join("out"))
            .env("TMPDIR", &self.dir)
            .env("FAKE_SYSROOT", self.dir.join("sysroot"))
            .envs(env.iter().copied())
            .output()
            .expect("обёртка не запущена");
        (
            output.status.code().expect("обёртка убита сигналом"),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

fn last_line(text: &str) -> &str {
    text.lines().last().unwrap_or_default()
}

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
    let out = argv.iter().position(|a| a == "--output").expect("--output") + 1;
    assert!(
        argv[out].ends_with("/out"),
        "результат не в каталоге обёртки: {}",
        argv[out]
    );
    assert!(
        !case.tree().join("mutants.out").exists(),
        "результат лёг в дерево"
    );
}

#[test]
fn bad_shard_arguments_are_refused_before_cargo_runs() {
    for (name, args) in [
        ("none", &[][..]),
        ("zero", &["0"][..]),
        ("word", &["many"][..]),
        ("negative", &["-3"][..]),
        ("k-equal-n", &["4", "4"][..]),
        ("k-word", &["4", "x"][..]),
    ] {
        let case = Case::new(&format!("bad-{name}"));
        let (code, _, stderr) = case.run(MUTANTS, args, &[]);
        assert_eq!(code, 64, "{name}: {stderr}");
        assert!(!stderr.is_empty(), "{name}: отказ молчит");
        assert!(case.argv("mutants").is_none(), "{name}: cargo вызван");
    }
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
fn coverage_refuses_in_one_line_without_llvm_tools_preview() {
    let case = Case::new("cov-refuse");
    let (exit, stdout, stderr) = case.run(COVERAGE, &[], &[]);
    assert_eq!(exit, 1, "{stdout}{stderr}");
    assert_eq!(
        stdout.lines().count(),
        1,
        "отказ не в одной строке: {stdout}"
    );
    assert!(
        stdout
            .trim_end()
            .ends_with("rustup component add llvm-tools-preview --toolchain 1.2.3"),
        "{stdout}"
    );
    assert!(
        case.argv("llvm-cov-nextest").is_none(),
        "cargo llvm-cov запущен без компонента"
    );
}

#[test]
fn coverage_names_the_totals_and_keeps_the_target_directory() {
    let case = Case::new("cov-ok");
    case.install_llvm_tools();
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[]);
    assert_eq!(exit, 0, "{stdout}");
    assert_eq!(
        last_line(&stdout),
        "coverage: lines 75.00% (750 of 1000), functions 80.00% (32 of 40), regions 75.00% (150 of 200); tests failed under instrumentation 0; profiles of another toolchain dropped 0"
    );
    let argv = case
        .argv("llvm-cov-nextest")
        .expect("cargo llvm-cov nextest не вызван");
    assert_eq!(
        &argv[..3],
        ["llvm-cov", "nextest", "--workspace"],
        "{argv:?}"
    );
    for word in ["--ignore-run-fail", "--no-report"] {
        assert!(argv.iter().any(|a| a == word), "нет {word} в {argv:?}");
    }
    let report = case
        .argv("llvm-cov-report")
        .expect("cargo llvm-cov report не вызван");
    assert!(report.iter().any(|a| a == "--summary-only"), "{report:?}");
    assert_eq!(case.target(), "/gate/target");
}

#[test]
fn tests_failed_under_instrumentation_are_named_and_do_not_hide_the_numbers() {
    let case = Case::new("cov-failed-tests");
    case.install_llvm_tools();
    let env = [("FAKE_FAILED", "dacc-cli::gate_diag a_test")];
    let (exit, stdout, _) = case.run(COVERAGE, &[], &env);
    assert_eq!(exit, 0, "{stdout}");
    assert!(
        stdout.contains("coverage: 1 tests failed under instrumentation:"),
        "{stdout}"
    );
    assert!(
        stdout.contains("FAIL [   0.5s] (  1/9) dacc-cli::gate_diag a_test"),
        "{stdout}"
    );
    assert!(
        last_line(&stdout).contains("tests failed under instrumentation 1;"),
        "{stdout}"
    );
    assert!(
        last_line(&stdout).starts_with("coverage: lines 75.00%"),
        "{stdout}"
    );
}

#[test]
fn a_profile_of_another_toolchain_is_dropped_and_counted_and_the_report_is_made_again() {
    let case = Case::new("cov-stray");
    case.install_llvm_tools();
    let stray = case.dir.join("stray.profraw");
    fs::write(&stray, "x").expect("профиль");
    let env = [("FAKE_STRAY", stray.to_str().expect("путь"))];
    let (exit, stdout, _) = case.run(COVERAGE, &[], &env);
    assert_eq!(exit, 0, "{stdout}");
    assert!(!stray.exists(), "профиль чужого тулчейна остался");
    assert!(
        last_line(&stdout).ends_with("profiles of another toolchain dropped 1"),
        "{stdout}"
    );
}

#[test]
fn coverage_failure_keeps_the_code_and_names_no_numbers() {
    let case = Case::new("cov-fail");
    case.install_llvm_tools();
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_CODE", "101")]);
    assert_eq!(exit, 101, "{stdout}");
    assert!(last_line(&stdout).contains("FAILED"), "{stdout}");

    let case = Case::new("cov-no-total");
    case.install_llvm_tools();
    let (exit, stdout, _) = case.run(COVERAGE, &[], &[("FAKE_NO_TOTAL", "1")]);
    assert_eq!(exit, 1, "{stdout}");
    assert!(last_line(&stdout).contains("no TOTAL row"), "{stdout}");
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
