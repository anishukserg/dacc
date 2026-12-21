//! Инвариант RFC-0004 «раннер запускает только глаголы cargo из закрытого списка
//! и всегда сохраняет полный журнал; прогон не заменяет калитку» исполняется
//! (работа w-dacc-run): каждый глагол списка доходит до cargo первым словом и
//! оставляет журнал обоих потоков, а перечень посторонних подкоманд и форм не
//! доходит до cargo вовсе; прогон не оставляет следов в реестре и git.

use crate::common;

use common::fake_cargo::FakeCargo;
use common::{Run, TempRepo};
use std::fs;

/// Слова, которые не глагол списка: подкоманды cargo, регистр, цепочки оболочки,
/// флаги и пустое слово на месте глагола.
const FOREIGN: [&str; 27] = [
    "run",
    "nextest-run",
    "publish",
    "install",
    "fmt",
    "fix",
    "bench",
    "clean",
    "update",
    "add",
    "remove",
    "tree",
    "metadata",
    "login",
    "yank",
    "owner",
    "search",
    "doc2",
    "TEST",
    "Clippy",
    "test;rm",
    "test && ls",
    "",
    "-V",
    "+nightly",
    "--help",
    "help",
];

/// Прогон `args` отказан кодом `marker` до cargo: код 2, cargo не запущен, журнала нет.
fn assert_refused_before_cargo(
    fake: &FakeCargo,
    repo: &TempRepo,
    args: &[&str],
    label: &str,
    marker: &str,
) {
    let run = fake.tool(&repo.root, args, "ok", &[]);
    assert_eq!(run.code, 2, "{label}: {}", run.output());
    assert!(run.stdout.contains(marker), "{label}: {}", run.output());
    assert!(fake.record().is_empty(), "{label}: cargo запускался");
    assert!(fake.logs().is_empty(), "{label}: журнал создан");
}

/// Глагол списка: cargo получил его первым словом; журнал по счёту `expected_logs` назван в
/// ответе. У nextest подкоманда всегда `run`. Возвращает ответ раннера.
fn run_listed_verb(fake: &FakeCargo, repo: &TempRepo, verb: &str, expected_logs: usize) -> Run {
    let run = fake.tool(&repo.root, &["run", verb], "ok", &[]);
    assert_eq!(run.code, 0, "{verb}: {}", run.output());
    assert_eq!(
        fake.args().first().map(String::as_str),
        Some(verb),
        "{verb}: cargo получил другое первое слово"
    );
    if verb == "nextest" {
        assert_eq!(
            fake.args().get(1).map(String::as_str),
            Some("run"),
            "nextest: подкоманда не run"
        );
    }
    let logs = fake.logs();
    assert_eq!(logs.len(), expected_logs, "{verb}: {logs:?}");
    run
}

#[dacc_derive::doc_anchor(id = "run-closed-verbs-enforced")]
#[test]
fn every_run_starts_only_a_listed_verb_and_keeps_the_full_log() {
    let repo = TempRepo::new("run-invariant");
    let fake = FakeCargo::new(&repo);
    fake.install_nextest();
    // Прогон не оставляет следов там, где калитка ищет доказательство.
    repo.write("doc/journal.toml", "# journal\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "probe"]);
    let journal = fs::read(repo.path("doc/journal.toml")).expect("журнал реестра");
    let refs = repo.git(&["for-each-ref"]);

    // Посторонние слова: отказ с кодом, cargo не запущен, журнала нет.
    for word in FOREIGN {
        assert_refused_before_cargo(
            &fake,
            &repo,
            &["run", word],
            &format!("{word:?}"),
            "run-verb-refused",
        );
    }

    // Аргументы, что правили бы дерево, запускали бы программы или подменяли бы
    // формат вывода, тоже не доходят до cargo.
    for arg in [
        "--fix",
        "--open",
        "--config=x",
        "-Zfoo",
        "--message-format=short",
    ] {
        assert_refused_before_cargo(&fake, &repo, &["run", "check", arg], arg, "run-arg-refused");
    }

    // Аргументы nextest, что подменили бы конфигурацию, собранные бинари или
    // оболочку теста, не доходят до cargo так же.
    for arg in [
        "--cargo-message-format=short",
        "--config-file=x.toml",
        "--tool-config-file=t:/x.toml",
        "--archive-file=a.tar.zst",
        "--binaries-metadata=b.json",
        "--cargo-metadata=c.json",
        "--debugger=gdb",
        "--tracer=strace",
    ] {
        assert_refused_before_cargo(
            &fake,
            &repo,
            &["run", "nextest", arg],
            arg,
            "run-arg-refused",
        );
    }

    // Каждый глагол списка: cargo получил его первым словом, а журнал хранит
    // оба потока и назван в ответе. У nextest подкоманда всегда `run`.
    for (at, verb) in ["test", "clippy", "check", "build", "doc", "nextest"]
        .into_iter()
        .enumerate()
    {
        let run = run_listed_verb(&fake, &repo, verb, at + 1);
        let named = run
            .stdout
            .lines()
            .find_map(|line| line.strip_prefix("source: "))
            .unwrap_or_else(|| panic!("{verb}: нет source:\n{}", run.output()))
            .to_owned();
        let text = fs::read_to_string(&named).expect("журнал, названный в ответе");
        assert!(text.contains("line to stdout"), "{verb}: {text}");
        assert!(text.contains("line to stderr"), "{verb}: {text}");
    }

    // Провал и смерть по сигналу сохраняют журнал так же.
    for mode in ["exit3", "signal"] {
        let before = fake.logs().len();
        let run = fake.tool(&repo.root, &["run", "test"], mode, &[]);
        assert_eq!(run.code, 1, "{mode}: {}", run.output());
        assert_eq!(fake.logs().len(), before + 1, "{mode}");
        assert!(
            run.stdout.contains("line to stdout"),
            "{mode}: {}",
            run.output()
        );
    }

    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(repo.git(&["for-each-ref"]), refs);
    assert_eq!(
        fs::read(repo.path("doc/journal.toml")).expect("журнал реестра"),
        journal
    );
}
