//! Дерево, с которым инструмент работать не умеет (ADR-2026-076, работа w-tool-tree-compat):
//! прежний отказ `tool-version-drift` для дерева новее инструмента, другого major и ниже порога
//! совместимости; сверка раньше записи в `commit` и `emit`; новая версия читает проекции,
//! написанные выпуском 1.0.0. Помощники — `compat_support`.
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::compat_support;
use crate::regen_support;

use compat_support::*;
use regen_support::*;

/// Сверка версии идёт раньше записи. `commit` (и с `--no-regen`) и `emit` всех видов, `--check`
/// тоже, на дереве, с которым инструмент не работает, — дерево новее инструмента, другого major,
/// ниже порога совместимости — отказывают кодом `tool-version-drift`, не тронув ни одного файла
/// и не сделав коммита. Иначе обычный `cargo dacc commit` инструмента 1.1 в дереве на 0.6
/// переписал бы его порождённые файлы формой 1.1 раньше, чем отказала бы калитка.
#[test]
fn commit_and_emit_check_the_version_before_they_write() {
    let repo = pinned_repo("compat-before-write");
    // (версия инструмента, закрепление дерева).
    let cases = [
        ("1.0.0", PIN),
        ("2.0.0", PIN),
        ("1.2.0", "2.0.0"),
        ("1.2.0", "1.0.0"),
        ("1.2.0", "0.6.0"),
    ];
    for (tool, pin) in cases {
        repo.write("Cargo.lock", &lock(pin));
        if !repo
            .git(&["status", "--porcelain", "--", "Cargo.lock"])
            .is_empty()
        {
            repo.git(&["add", "Cargo.lock"]);
            repo.git(&["commit", "-q", "--no-verify", "-m", "the pin of the case"]);
        }
        repo.write("tracked.txt", &format!("{tool} {pin}\n"));
        let env = [("DACC_TEST_TOOL_VERSION", tool)];
        let tip = head(&repo);
        let before = generated(&repo);
        let status = repo.git(&["status", "--porcelain"]);
        let untouched = |what: &str| {
            assert_eq!(generated(&repo), before, "{what}: tool {tool}, pin {pin}");
            assert_eq!(head(&repo), tip, "{what}: tool {tool}, pin {pin}");
            assert_eq!(
                repo.git(&["status", "--porcelain"]),
                status,
                "{what}: tool {tool}, pin {pin}"
            );
        };

        for flags in [&[][..], &["--no-regen"][..]] {
            let mut args = vec!["commit", "-m", SUBJECT, "-m", TRAILER];
            args.extend_from_slice(flags);
            args.extend_from_slice(&["--", "tracked.txt"]);
            let run = repo.tool_env(&args, &env);
            assert_eq!(
                run.code,
                2,
                "commit {flags:?}, tool {tool}, pin {pin}: {}",
                run.output()
            );
            assert!(
                run.verdict().ends_with("[tool-version-drift]"),
                "commit {flags:?}, tool {tool}, pin {pin}: {}",
                run.output()
            );
            assert!(
                run.stdout.contains(&format!("the tool runs {tool}")),
                "{}",
                run.output()
            );
            untouched(&format!("commit {flags:?}"));
        }
        for kind in ["all", "workspace", "rules", "changelog"] {
            for check in [false, true] {
                let mut args = vec!["emit", kind];
                if check {
                    args.push("--check");
                }
                let run = repo.tool_env(&args, &env);
                let what = format!("emit {kind} check={check}, tool {tool}, pin {pin}");
                assert_eq!(run.code, 1, "{what}: {}", run.output());
                assert!(
                    run.verdict().ends_with("[tool-version-drift]"),
                    "{what}: {}",
                    run.output()
                );
                untouched(&what);
            }
        }
        repo.git(&["checkout", "--", "tracked.txt"]);
    }
}

/// Проекции, как их писал выпуск 1.0.0: `cargo dacc emit workspace` и `emit rules`, собранные из
/// тега v1.0.0, на этом же дереве (две ветки члена `alpha` на `beta`). Снимок прежнего вида —
/// заголовок в одну строку и зависимости без вида; `dacc.rules` и `dacc.allow` тем же текстом.
const OLD_SNAPSHOT: &str = "# порождено cargo dacc emit workspace — не править\nalpha\tcrates/alpha\tsrc/lib.rs\tlints=none\tbuild=no\tdeps=beta\nbeta\tcrates/beta\tsrc/lib.rs\tlints=none\tbuild=no\tdeps=\n";
const OLD_RULES: &str = "# порождено cargo dacc emit rules — не править\nr-file-size\tfile-lines\tlimit=5,test_limit=10\n";
const OLD_ALLOW: &str = "# порождено cargo dacc emit rules — не править\n";

/// Новая версия читает старую форму проекций: шаг правил и `cargo dacc rules` судят дерево по
/// файлам, которые написал выпуск 1.0.0, — снимок без видов зависимостей, `dacc.rules` и
/// `dacc.allow` его вида. Закреплённая сборка читает те же файлы, поэтому инструмент их не
/// переписывает, а судит как есть.
#[test]
fn the_rules_read_the_projections_written_by_release_1_0_0() {
    let repo = pinned_repo("compat-rules-old-form");
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nbeta = { path = \"../beta\" }\n",
    );
    repo.write("doc/workspace.tsv", OLD_SNAPSHOT);
    repo.write("dacc.rules", OLD_RULES);
    for member in ["alpha", "beta"] {
        repo.write(&format!("crates/{member}/dacc.allow"), OLD_ALLOW);
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "the files of 1.0.0"]);

    // Контроль: это и правда старая форма: инструмент закрепления называет снимок устаревшим.
    let control = repo.tool_env(
        &["emit", "workspace", "--check"],
        &[("DACC_TEST_TOOL_VERSION", PIN)],
    );
    assert_eq!(control.code, 1, "{}", control.output());
    assert!(control.output().contains("stale"), "{}", control.output());

    let clean = newer(&repo, &["rules"]);
    assert_eq!(clean.code, 0, "{}", clean.output());
    assert!(
        clean.verdict().starts_with("RULES OK"),
        "{}",
        clean.output()
    );

    // Правило из старой проекции действует: файл длиннее пяти строк назван.
    repo.write("crates/alpha/src/big.rs", BIG_FILE);
    let broken = newer(&repo, &["rules"]);
    assert_eq!(broken.code, 1, "{}", broken.output());
    assert!(broken.stdout.contains("big.rs"), "{}", broken.output());
    assert!(!broken.output().contains("stale"), "{}", broken.output());
}

/// Дерево, с которым инструмент работать не умеет, получает прежний отказ `tool-version-drift`
/// с советом: дерево новее инструмента, другой major и закрепление ниже порога совместимости.
#[test]
fn a_tree_the_tool_cannot_work_with_is_refused() {
    let repo = pinned_repo("compat-refused");
    // (версия инструмента, закрепление дерева, слово в тексте отказа).
    let cases = [
        ("1.0.0", PIN, "newer than the tool"),
        ("2.0.0", PIN, "major"),
        ("1.2.0", "2.0.0", "major"),
        ("1.2.0", "1.0.0", "below 1.1.0"),
        ("1.2.0", "0.6.0", "major"),
    ];
    for (tool, pin, word) in cases {
        repo.write("Cargo.lock", &lock(pin));
        let env = [("DACC_TEST_TOOL_VERSION", tool)];
        let gate = repo.tool_env(&["gate"], &env);
        assert_eq!(gate.code, 2, "tool {tool}, pin {pin}: {}", gate.output());
        assert!(
            gate.verdict().ends_with("[tool-version-drift]"),
            "tool {tool}, pin {pin}: {}",
            gate.output()
        );
        assert!(gate.output().contains(word), "{word}: {}", gate.output());
        let drop = repo.tool_env(&["work", "drop", "w-001", "--reason", "снята"], &env);
        assert_eq!(drop.code, 1, "tool {tool}, pin {pin}: {}", drop.output());
        assert!(
            drop.verdict().ends_with("[tool-version-drift]"),
            "tool {tool}, pin {pin}: {}",
            drop.output()
        );
        // `work done` сверяет версию первым: до перепорождения, проверки работы и калитки.
        let done = repo.tool_env(
            &["work", "done", "w-001", "-m", SUBJECT, "--", "tracked.txt"],
            &env,
        );
        assert_eq!(done.code, 1, "tool {tool}, pin {pin}: {}", done.output());
        assert!(
            done.verdict().ends_with("[tool-version-drift]"),
            "tool {tool}, pin {pin}: {}",
            done.output()
        );
        assert_eq!(
            repo.git(&["status", "--porcelain", "--", "doc/journal.toml"]),
            ""
        );
    }
    // Закрепление не ниже порога и не новее: инструмент работает.
    repo.write("Cargo.lock", &lock("1.1.7"));
    let ok = repo.tool_env(
        &["work", "drop", "w-001", "--reason", "снята"],
        &[("DACC_TEST_TOOL_VERSION", "1.9.0")],
    );
    assert_eq!(ok.code, 0, "{}", ok.output());
}
