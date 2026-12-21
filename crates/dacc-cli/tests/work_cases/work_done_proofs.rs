//! `work done`: доказательства и права приземления одним коммитом
//! (ADR-2026-063) — RedBefore (названный и найденный сам), ослабление
//! храповика, право приземления, подпись, машинный исход.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::done_support;
use crate::work_support;

use done_support::*;
use work_support::*;

/// (d): дефект без --red-before отказан до калитки, зелёный на родителе тест
/// дефекта не доказывает, коммита нет, журнал нетронут; с названным красным
/// тестом приземляется одним коммитом.
#[test]
fn done_demands_red_before_for_a_defect_fix() {
    let repo = done_repo("done-red-before");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    let subject = "[FIX](cli): расхождение закрыто";

    // Тест, зелёный на родителе, дефект не доказывает.
    repo.write("tests/green.rs", "#[test]\nfn always_green() {}\n");
    let green = done(
        &repo,
        "w-003",
        &[
            "-m",
            subject,
            "--red-before",
            "always_green",
            "--",
            "tests/green.rs",
        ],
    );
    assert_refused_untouched(&repo, &green, &before, &journal);
    assert!(
        green.stdout.contains("red-before-green"),
        "{}",
        green.output()
    );
    std::fs::remove_file(repo.path("tests/green.rs")).expect("тест убран");

    // Без названного теста и без красного теста в коммите дефект отвергается.
    repo.write(
        "src/lib.rs",
        "//! Probe crate for the full gate.\n\n/// Починено.\npub fn fixed() -> bool {\n    true\n}\n",
    );
    let refused = done(&repo, "w-003", &["-m", subject, "--", "src/lib.rs"]);
    assert_refused_untouched(&repo, &refused, &before, &journal);
    assert!(
        refused.stdout.contains("red-before-none-found"),
        "{}",
        refused.output()
    );
    fix(&repo);
    let paths = ["--", "src/lib.rs", "tests/probe.rs"];

    let count = commits(&repo);
    let mut good = vec!["-m", subject, "--red-before", "probe_was_red"];
    good.extend(paths);
    let run = done(&repo, "w-003", &good);
    assert_ok(&run);
    assert_eq!(commits(&repo), count + 1, "{}", run.output());
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("red_before = \"probe_was_red\""),
        "{journal}"
    );
    assert!(journal.contains("commit = \"self\""), "{journal}");
}

/// (d): ослабление храповика без причины или без права отказано до коммита.
#[test]
fn done_keeps_the_loosening_guarantees() {
    let repo = done_repo("done-loosen");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    let subject = "[CHORE](cli): долг";

    // Без трейлера Dacc-Loosen — отказ, называющий ручку, даже у профиля с правом.
    let run = done(&repo, "w-002", &["-m", subject, "--", "dacc.allow"]);
    assert_refused_untouched(&repo, &run, &before, &journal);
    assert!(
        run.stdout.contains("loosening-unstated"),
        "{}",
        run.output()
    );

    // С трейлером, но у профиля без права loosen — отказ.
    let with_reason = [
        "-m",
        subject,
        "--trailer",
        "Dacc-Loosen: осознанное решение",
        "--",
        "dacc.allow",
    ];
    let mut args = vec!["work", "done", "w-002"];
    args.extend(with_reason);
    let run = repo.tool_env(&args, &[("DACC_EXECUTOR", "a-plain")]);
    assert_refused_untouched(&repo, &run, &before, &journal);
    assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
    assert!(run.stdout.contains("src/big.rs"), "{}", run.output());
}

/// Профиль без права приземления работу не приземляет, и коммита нет.
#[test]
fn done_keeps_the_landing_right() {
    let repo = done_repo("done-landing-right");
    let before = head(&repo);
    feature(&repo);
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
        &[("DACC_EXECUTOR", "a-nobody")],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(head(&repo), before);
    assert!(!repo.path("doc/journal.toml").exists());
}

/// Машинный исход: команда называется `work done`, отказ несёт код причины.
#[test]
fn done_reports_a_json_outcome() {
    let repo = done_repo("done-json");
    repo.write("src/lib.rs", LIB_AFTER);
    let run = done(
        &repo,
        "w-003",
        &[
            "-m",
            "[FIX](cli): расхождение закрыто",
            "--format",
            "json",
            "--",
            "src/lib.rs",
        ],
    );
    assert_eq!(run.code, 1, "{}", run.output());
    let last = run.verdict();
    assert!(last.contains("\"command\":\"work done\""), "{last}");
    assert!(
        last.contains("\"code\":\"red-before-none-found\""),
        "{last}"
    );
}

/// Дефект с происхождением Defect без `--red-before`: красный тест коммита
/// находится сам, как в `work land`; работа приземляется ОДНИМ коммитом, и
/// событие несёт найденный RedBefore.
#[test]
fn done_finds_the_red_before_of_a_defect_itself() {
    let repo = done_repo("done-red-detect");
    let before = commits(&repo);
    fix(&repo);
    let run = done(
        &repo,
        "w-004",
        &[
            "-m",
            "[FIX](cli): дефект закрыт",
            "--",
            "src/lib.rs",
            "tests/probe.rs",
        ],
    );
    assert_ok(&run);
    assert_eq!(commits(&repo), before + 1, "{}", run.output());
    assert!(
        run.stdout.contains("red-before: detected"),
        "{}",
        run.output()
    );
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("red_before = \"probe::probe_was_red\""),
        "{journal}"
    );
    assert!(journal.contains("commit = \"self\""), "{journal}");
}

/// Подписанное ослабление `work done` не приземляет: подписать несуществующий
/// коммит нельзя. Отказ называет путь — commit и work land.
#[test]
fn done_refuses_a_signature_requirement_with_a_fix() {
    let repo = done_repo("done-signature");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\nloosen_requires_signature = \"true\"\n",
    );
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[CHORE](cli): долг",
            "--trailer",
            "Dacc-Loosen: осознанное решение",
            "--",
            "dacc.allow",
            "dacc.toml",
        ],
        &[("DACC_EXECUTOR", "a-loosener")],
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
    assert!(
        run.stdout.contains("loosen-signature-not-for-done"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains("use cargo dacc commit and then cargo dacc work land"),
        "{}",
        run.output()
    );
}

/// Права решают по HEAD, родителю будущего коммита: профиль, выдавший себе
/// loosen в том же коммите работы, этим коммитом права не получает.
#[test]
fn done_does_not_trust_a_self_granted_loosen_right() {
    let repo = done_repo("done-self-grant");
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    repo.write(
        "doc/admission/a-plain.rs",
        &PLAIN_PROFILE.replace("loosen: false", "loosen: true"),
    );
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[CHORE](cli): себе право",
            "--trailer",
            "Dacc-Loosen: осознанное решение",
            "--",
            "doc/admission/a-plain.rs",
        ],
        &[("DACC_EXECUTOR", "a-plain")],
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
    assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
    assert!(
        run.stdout.contains("admission a-plain: loosen"),
        "{}",
        run.output()
    );
}

/// Выдача права коммитом A, не приземлённым держателем права, не действует и
/// для `work done` в коммите B.
#[test]
fn done_does_not_use_an_unlanded_grant() {
    let repo = done_repo("done-unlanded-grant");
    repo.write(
        "doc/admission/a-plain.rs",
        &PLAIN_PROFILE.replace("loosen: false", "loosen: true"),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): себе право",
        "-m",
        "Dacc-Work: w-001\nDacc-Loosen: осознанное решение",
    ]);
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    let run = repo.tool_env(
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[CHORE](cli): долг",
            "--trailer",
            "Dacc-Loosen: осознанное решение",
            "--",
            "dacc.allow",
        ],
        &[("DACC_EXECUTOR", "a-plain")],
    );
    assert_refused_untouched(&repo, &run, &before, &journal);
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    assert!(run.stdout.contains("w-001"), "{}", run.output());
}
