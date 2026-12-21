//! Отказы команды `cargo dacc run` (решение 73, ограничения 1 и 2): только
//! глаголы из закрытого списка; до первого `--` не проходят аргументы, меняющие,
//! что исполняется или как читается вывод; после `--` аргументы идут тестовому
//! бинарю как есть. Отказ — код причины и код выхода 2, cargo не запускается.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::fake_cargo::FakeCargo;
use common::json::parse;
use common::{tool_at, Run, TempRepo};

fn probe(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo
}

/// Отказ: код 2, код причины в тексте, вердикт `RUN REFUSED` последней строкой,
/// каталога сборки у пробы нет — cargo не запускался.
fn assert_refused(repo: &TempRepo, args: &[&str], code: &str, named: &str) {
    let run = tool_at(&repo.root, args, &[]);
    assert_eq!(run.code, 2, "{args:?}: {}", run.output());
    assert!(run.stdout.contains(code), "{args:?}: {}", run.output());
    assert!(run.stdout.contains(named), "{args:?}: {}", run.output());
    assert!(
        run.verdict().starts_with("RUN REFUSED"),
        "{args:?}: {}",
        run.output()
    );
    assert!(!repo.path("target").exists(), "{args:?}: cargo запускался");
}

#[test]
fn a_verb_outside_the_closed_list_is_refused_naming_the_allowed_ones() {
    let repo = probe("run-verb-refused");
    for verb in [
        "run", "bench", "publish", "tree", "fmt", "install", "+nightly",
    ] {
        assert_refused(
            &repo,
            &["run", verb],
            "run-verb-refused",
            "allowed: test, clippy, check, build, doc, nextest",
        );
    }
    // Флаг на месте глагола — не глагол; цепочка и оболочка не разбираются.
    assert_refused(
        &repo,
        &["run", "--release", "test"],
        "run-verb-refused",
        "--release",
    );
    assert_refused(&repo, &["run", "test;ls"], "run-verb-refused", "test;ls");
}

#[test]
fn a_missing_verb_is_a_usage_refusal() {
    let repo = probe("run-no-verb");
    assert_refused(
        &repo,
        &["run"],
        "usage",
        "run <test|clippy|check|build|doc|nextest>",
    );
    assert_refused(
        &repo,
        &["run", "--", "test"],
        "usage",
        "run <test|clippy|check|build|doc|nextest>",
    );
}

#[test]
fn arguments_that_change_what_runs_or_how_the_output_reads_are_refused() {
    let repo = probe("run-arg-refused");
    let cases: [(&[&str], &str); 11] = [
        (&["--config", "build.jobs=1"], "--config"),
        (&["--config=build.jobs=1"], "--config=build.jobs=1"),
        (&["-Z", "unstable-options"], "-Z"),
        (&["-Zunstable-options"], "-Zunstable-options"),
        (&["-qZ", "help"], "-qZ"),
        (&["--message-format", "short"], "--message-format"),
        (&["--message-format=short"], "--message-format=short"),
        (
            &["-p", "probe", "--message-format=json"],
            "--message-format=json",
        ),
        // Правят исходники дерева и запускают программы вне прогона.
        (&["--fix"], "--fix"),
        (&["--fix", "--allow-dirty"], "--fix"),
        (&["--open"], "--open"),
    ];
    for verb in ["test", "clippy", "doc"] {
        for (extra, named) in cases {
            let mut args = vec!["run", verb];
            args.extend_from_slice(extra);
            assert_refused(&repo, &args, "run-arg-refused", named);
        }
    }
    // Тот же отказ до `--` стоит и после значения чужого флага.
    assert_refused(
        &repo,
        &["run", "test", "-p", "probe", "--config", "x=1"],
        "run-arg-refused",
        "--config",
    );
}

#[test]
fn a_value_of_a_short_flag_is_not_mistaken_for_the_unstable_flag() {
    // `-pFooZ`-подобные значения: после флага со значением кластер не читается.
    let repo = probe("run-arg-short-value");
    let fake = FakeCargo::new(&repo);
    let run = fake.tool(&repo.root, &["run", "check", "-pZebra", "-j2"], "ok", &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        fake.args(),
        ["check", "--message-format=json", "-pZebra", "-j2"]
    );
}

#[test]
fn arguments_after_the_double_dash_are_not_checked() {
    let repo = probe("run-after-dashes");
    let fake = FakeCargo::new(&repo);
    let tail = [
        "--config",
        "-Z",
        "-Zfoo",
        "--message-format=short",
        "--fix",
        "--open",
        "--format",
        "json",
    ];
    let mut args = vec!["run", "test", "--"];
    args.extend_from_slice(&tail);
    let run = fake.tool(&repo.root, &args, "ok", &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "RUN OK test", "{}", run.output());
    assert!(!run.stdout.contains("run-arg-refused"), "{}", run.output());
    // Хвост дошёл до cargo как есть, а JSON вставлен до `--`; `--format json` из
    // хвоста не стал нашим флагом — исхода в выводе нет.
    let mut expected = vec!["test", "--message-format=json", "--"];
    expected.extend_from_slice(&tail);
    assert_eq!(fake.args(), expected);
    assert!(!run.stdout.contains("dacc-outcome"), "{}", run.output());
}

#[test]
fn a_refusal_in_json_is_an_error_object_and_an_outcome() {
    let repo = probe("run-refusal-json");
    for (args, code) in [
        (["run", "bench", "--format", "json"], "run-verb-refused"),
        (["run", "--format", "json", "bench"], "run-verb-refused"),
    ] {
        let run = tool_at(&repo.root, &args, &[]);
        assert_eq!(run.code, 2, "{}", run.output());
        let lines: Vec<&str> = run.stdout.lines().collect();
        let error = parse(lines[lines.len() - 2]);
        assert_eq!(error.get("schema").text(), "dacc-error");
        assert_eq!(error.get("code").text(), code);
        let outcome = parse(lines[lines.len() - 1]);
        assert_eq!(outcome.get("schema").text(), "dacc-outcome");
        assert_eq!(outcome.get("command").text(), "run");
        assert_eq!(outcome.get("code").text(), code);
        assert_eq!(outcome.get("verdict").text(), "REFUSED");
    }
    let args = tool_at(
        &repo.root,
        &["run", "test", "--config=x", "--format", "json"],
        &[],
    );
    assert_eq!(args.code, 2, "{}", args.output());
    let outcome = parse(args.verdict());
    assert_eq!(outcome.get("code").text(), "run-arg-refused");
}

#[test]
fn the_format_flag_is_ours_only_before_the_double_dash() {
    let repo = probe("run-format-flag");
    let fake = FakeCargo::new(&repo);
    let json = |args: &[&str]| -> Run { fake.tool(&repo.root, args, "ok", &[]) };
    // До глагола и после него — наш флаг, в cargo он не идёт.
    for args in [
        ["run", "--format", "json", "check", "-q"],
        ["run", "check", "-q", "--format", "json"],
    ] {
        let run = json(&args);
        assert_eq!(run.code, 0, "{}", run.output());
        let outcome = parse(run.verdict());
        assert_eq!(outcome.get("schema").text(), "dacc-outcome");
        assert_eq!(outcome.get("command").text(), "run");
        assert_eq!(fake.args(), ["check", "--message-format=json", "-q"]);
    }
    // `text` — тот же текст; негодное значение — отказ, как у соседних команд.
    let text = json(&["run", "check", "--format", "text"]);
    assert_eq!(text.verdict(), "RUN OK check", "{}", text.output());
    for args in [
        ["run", "check", "--format", "yaml"],
        ["run", "check", "--format", "xml"],
    ] {
        let run = json(&args);
        assert_eq!(run.code, 2, "{args:?}: {}", run.output());
        assert!(run.stdout.contains("format-invalid"), "{}", run.output());
    }
    let missing = json(&["run", "check", "--format"]);
    assert_eq!(missing.code, 2, "{}", missing.output());
    assert!(
        missing.stdout.contains("format-invalid"),
        "{}",
        missing.output()
    );
}

#[test]
fn help_lists_the_command_as_a_gate_class_reader_of_the_tree() {
    let repo = probe("run-help");
    let json = tool_at(&repo.root, &["help", "--format", "json"], &[]);
    assert_eq!(json.code, 0, "{}", json.output());
    let help = parse(json.stdout.trim());
    let command = help
        .get("commands")
        .list()
        .iter()
        .find(|command| command.get("command").text() == "run")
        .expect("run в справке");
    assert!(
        command
            .get("usage")
            .text()
            .starts_with("run <test|clippy|check|build|doc|nextest> [cargo args]"),
        "{}",
        command.get("usage").text()
    );
    assert_eq!(command.get("cost").text(), "gate");
    // Как у калитки: пишет только в каталог сборки, реестр и git не трогает.
    let gate = help
        .get("commands")
        .list()
        .iter()
        .find(|command| command.get("command").text() == "gate")
        .expect("gate в справке");
    assert_eq!(command.get("mutates"), gate.get("mutates"));
    assert_eq!(command.get("answer").text(), "outcome");
    let text = tool_at(&repo.root, &["help"], &[]);
    let line = text
        .stdout
        .lines()
        .find(|line| line.starts_with("run <test|clippy|check|build|doc|nextest>"))
        .unwrap_or_else(|| panic!("run в справке:\n{}", text.stdout));
    assert!(!line.contains("[mutates]"), "{line}");
}
