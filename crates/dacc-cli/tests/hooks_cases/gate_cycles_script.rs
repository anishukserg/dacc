//! Скрипт шага циклов `tools/gate/cycles` (работа w-gate-cycles): POSIX sh, который зовёт
//! rustqual по каждому члену снимка `doc/workspace.tsv`. Сценарии идут с подставным `rustqual` в
//! PATH, поэтому проходят на машине без rustqual 1.8.3: обёртка документа, каталоги членов, код
//! ошибки, `--version`, отключённый поиск настройки в каталогах-предках.

use crate::common::TempRepo;
use std::process::Command;

/// Скрипт шага из дерева проекта: проверяется он сам.
const SCRIPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tools/gate/cycles"
));

/// Подставной `rustqual`: `--version` печатает версию; иначе дописывает argv в файл рядом с собой
/// и печатает документ, где `coupling` есть, только если вызов передал `--config /dev/null`
/// (так подставной ведёт себя, как настоящий с `rustqual.toml` в предке); каталог
/// `FAKE_FAIL_DIR` даёт код `FAKE_CODE`, каталог `FAKE_EMPTY_DIR` — пустой вывод.
const FAKE_RUSTQUAL: &str = r#"#!/bin/sh
if [ "$1" = --version ]; then
    echo "rustqual 1.8.3"
    exit 0
fi
echo "$*" >> "$(dirname "$0")/argv"
for dir; do :; done
[ "$dir" = "${FAKE_EMPTY_DIR-}" ] && exit 0
[ "$dir" = "${FAKE_FAIL_DIR-}" ] && exit "${FAKE_CODE:-1}"
case " $* " in
*" --config /dev/null "*) printf '{\n  "coupling": {"cycles": []}\n}\n' ;;
*) printf '{\n  "summary": {}\n}\n' ;;
esac
"#;

/// Снимок: корень в `src/` (alpha), корень в каталоге члена (beta), корневой крейт дерева (root).
const SNAPSHOT: &str = "# header line\n\nalpha\tcrates/alpha\tsrc/lib.rs\tlints=own\nbeta\tcrates/beta\tlib.rs\nroot\t.\tsrc/main.rs\n";

fn case_with(name: &str, snapshot: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.executable("tools/gate/cycles", SCRIPT);
    repo.executable("bin/rustqual", FAKE_RUSTQUAL);
    repo.write("doc/workspace.tsv", snapshot);
    repo
}

fn case(name: &str) -> TempRepo {
    case_with(name, SNAPSHOT)
}

/// Итог запуска: код, stdout, stderr.
struct Ran {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// Запуск скрипта из чужого каталога, с подставным rustqual впереди PATH; `None` — не запустился.
fn run(repo: &TempRepo, args: &[&str], env: &[(&str, &str)]) -> Option<Ran> {
    let output = Command::new(repo.path("tools/gate/cycles"))
        .args(args)
        .current_dir(repo.path("bin"))
        .env("PATH", repo.path_with(&repo.path("bin")))
        .envs(env.iter().copied())
        .output()
        .ok()?;
    Some(Ran {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn argv(repo: &TempRepo) -> String {
    std::fs::read_to_string(repo.path("bin/argv")).unwrap_or_default()
}

#[test]
fn every_member_gets_a_document_with_the_report_of_its_directory() {
    let repo = case("cycles-script-wrap");
    let ran = run(&repo, &[], &[]).expect("скрипт запущен");
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let report = "{\n  \"coupling\": {\"cycles\": []}\n}\n";
    let expected = ["alpha", "beta", "root"]
        .map(|member| format!("{{\"member\":\"{member}\",\"report\":{report}}}\n"))
        .concat();
    assert_eq!(ran.stdout, expected);
    // Комментарий и пустая строка снимка пропущены; каталог анализа — каталог корня цели: `src/lib.rs`
    // даёт `<член>/src`, `lib.rs` — `<член>`, корневой крейт — `src`, а не `./src` и не `.`;
    // `--config /dev/null` отключает `rustqual.toml` в предках, иначе в отчёте нет `coupling`.
    let flags = "--json --no-fail --config /dev/null";
    assert_eq!(
        argv(&repo),
        format!("{flags} crates/alpha/src\n{flags} crates/beta\n{flags} src\n")
    );
}

#[test]
fn a_failing_rustqual_stops_the_script_with_its_code() {
    let repo = case("cycles-script-code");
    let env = [("FAKE_FAIL_DIR", "crates/beta"), ("FAKE_CODE", "3")];
    let ran = run(&repo, &[], &env).expect("скрипт запущен");
    assert_eq!(ran.code, Some(3), "{}", ran.stdout);
    assert!(
        ran.stdout.starts_with("{\"member\":\"alpha\""),
        "{}",
        ran.stdout
    );
    assert!(!ran.stdout.contains("\"root\""), "{}", ran.stdout);
    let argv = argv(&repo);
    assert!(!argv.lines().any(|line| line.ends_with(" src")), "{argv}");
}

#[test]
fn an_empty_rustqual_output_makes_a_broken_document_not_an_empty_report() {
    let repo = case("cycles-script-empty");
    let ran = run(&repo, &[], &[("FAKE_EMPTY_DIR", "crates/alpha/src")]).expect("скрипт запущен");
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        ran.stdout
            .starts_with("{\"member\":\"alpha\",\"report\":}\n"),
        "{}",
        ran.stdout
    );
}

#[test]
fn the_version_flag_is_the_version_of_rustqual() {
    let repo = case("cycles-script-version");
    let ran = run(&repo, &["--version"], &[]).expect("скрипт запущен");
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(ran.stdout, "rustqual 1.8.3\n");
    assert_eq!(argv(&repo), "", "версия не запускает анализ");
}

#[test]
fn a_member_without_the_root_column_refuses_the_script() {
    let repo = case_with(
        "cycles-script-no-root",
        "alpha\tcrates/alpha\tsrc/lib.rs\nbeta\tcrates/beta\ngamma\tcrates/gamma\tsrc/lib.rs\n",
    );
    let ran = run(&repo, &[], &[]).expect("скрипт запущен");
    assert_ne!(ran.code, Some(0), "{}", ran.stdout);
    assert!(ran.stderr.contains("beta"), "{}", ran.stderr);
    assert!(!ran.stdout.contains("gamma"), "{}", ran.stdout);
    assert!(!argv(&repo).contains("crates/beta"), "{}", argv(&repo));
}
