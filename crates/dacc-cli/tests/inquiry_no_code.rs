//! Исследование не добавляет код (инвариант i-investigation-no-code): коммит,
//! все трейлеры `Dacc-Work` которого называют работы происхождения Inquiry,
//! меняет только реестр и Markdown. Правило держат оба пути — команда commit
//! (хук commit-msg по индексу) и `msg-check --range` по истории.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 4 места на 2026-12-15")]

mod common;

use common::{Run, TempRepo};

const INQUIRY: &str = "dacc_work::work!(\"w-inq\",\n    title: NonEmptyStr::new(\"Вопрос\"),\n    origin: WorkOrigin::Inquiry { question: NonEmptyStr::new(\"Как?\"), produces: InquiryOutcome::Adr, timebox_days: NonZeroU16::new(3).unwrap() },\n);\n";
const DECISION: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";

/// Cargo.lock дерева, закрепляющий dacc-work этой версии.
fn lock(version: &str) -> String {
    format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
}

/// Репозиторий с таксономией, исследованием w-inq, решением w-dec, хуком
/// commit-msg и базовым коммитом, прошедшим этот хук.
fn repo_with_works(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-inq.rs", INQUIRY);
    repo.write("doc/work/w-dec.rs", DECISION);
    repo.write("Cargo.lock", &lock("1.0.0"));
    repo.set_tool_version("1.0.0");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

fn message(kind: &str, works: &[&str]) -> String {
    let trailers: String = works.iter().map(|w| format!("Dacc-Work: {w}\n")).collect();
    format!("[{kind}](cli): изменение\n\n{trailers}")
}

fn commit(repo: &TempRepo, message: &str, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", message);
    let mut args = vec!["commit", "-F", file.to_str().expect("путь в UTF-8"), "--"];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Коммит без хуков — путь мимо хука, который проверяет CI по диапазону.
fn commit_raw(repo: &TempRepo, message: &str) -> String {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", message]);
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

#[test]
fn commit_of_inquiry_refuses_code() {
    let repo = repo_with_works("inquiry-commit-code");
    let head = repo.git(&["rev-parse", "HEAD"]);
    repo.write("crates/x/src/lib.rs", "pub fn f() {}\n");
    repo.write("doc/note.rs", "// заметка\n");
    let run = commit(
        &repo,
        &message("ADR", &["w-inq"]),
        &["crates/x/src/lib.rs", "doc/note.rs"],
    );
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("inquiry-lands-code"), "{out}");
    assert!(out.contains("crates/x/src/lib.rs"), "{out}");
    assert!(out.contains("w-inq"), "{out}");
    assert!(!out.contains("doc/note.rs"), "{out}");
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head, "коммит создан");
}

#[test]
fn commit_of_inquiry_accepts_registry_and_markdown() {
    let repo = repo_with_works("inquiry-commit-ok");
    repo.write("doc/adr/a-x.rs", "// решение\n");
    repo.write("site/src/page.md", "# страница\n");
    repo.write("research/notes.md", "# заметки\n");
    let run = commit(
        &repo,
        &message("ADR", &["w-inq"]),
        &["doc/adr/a-x.rs", "site/src/page.md", "research/notes.md"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn commit_with_a_non_inquiry_work_may_change_code() {
    let repo = repo_with_works("inquiry-commit-mixed");
    repo.write("crates/x/src/lib.rs", "pub fn f() {}\n");
    let run = commit(
        &repo,
        &message("FEAT", &["w-inq", "w-dec"]),
        &["crates/x/src/lib.rs"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

#[test]
fn range_refuses_an_inquiry_commit_that_landed_code() {
    let repo = repo_with_works("inquiry-range");
    let base = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();

    repo.write("doc/adr/a-x.rs", "// решение\n");
    repo.write("site/src/page.md", "# страница\n");
    commit_raw(&repo, &message("ADR", &["w-inq"]));
    repo.write("crates/x/src/lib.rs", "pub fn f() {}\n");
    commit_raw(&repo, &message("FEAT", &["w-inq", "w-dec"]));

    let run = repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "MSG-CHECK OK (2)", "{}", run.output());

    repo.write("crates/x/src/main.rs", "fn main() {}\n");
    repo.write("doc/extra.rs", "// ещё\n");
    let bad = commit_raw(&repo, &message("ADR", &["w-inq"]));
    let run = repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "MSG-CHECK REFUSED: 1 of 3",
        "{}",
        run.output()
    );
    assert!(run.stderr.contains(&bad[..12]), "{}", run.output());
    assert!(
        run.stderr.contains("inquiry-lands-code"),
        "{}",
        run.output()
    );
    assert!(
        run.stderr.contains("crates/x/src/main.rs"),
        "{}",
        run.output()
    );
    assert!(!run.stderr.contains("doc/extra.rs"), "{}", run.output());
}

#[test]
fn range_checks_a_root_commit_and_a_custom_registry_dir() {
    let repo = TempRepo::new("inquiry-root");
    repo.write("dacc.toml", "doc = \"registry\"\n");
    repo.write("registry/taxonomy.rs", TAXONOMY);
    repo.write("registry/work/w-inq.rs", INQUIRY);
    repo.write("Cargo.lock", &lock("1.0.0-dev"));
    repo.set_tool_version("1.0.0-dev");
    repo.write("doc/notes.rs", "// не реестр\n");
    let root = commit_raw(&repo, &message("ADR", &["w-inq"]));
    let run = repo.tool(&["msg-check", "--range", "HEAD"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains(&root[..12]), "{}", run.output());
    assert!(
        run.stderr.contains("inquiry-lands-code"),
        "{}",
        run.output()
    );
    assert!(run.stderr.contains("doc/notes.rs"), "{}", run.output());
    assert!(!run.stderr.contains("registry/work"), "{}", run.output());
}

#[test]
fn range_accepts_a_root_commit_of_registry_only() {
    let repo = TempRepo::new("inquiry-root-ok");
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-inq.rs", INQUIRY);
    repo.write("README.md", "# проект\n");
    commit_raw(&repo, &message("ADR", &["w-inq"]));
    let run = repo.tool(&["msg-check", "--range", "HEAD"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Диапазон не судит историю задним числом: коммит, чей Cargo.lock закрепляет
/// dacc-work ниже 1.0.0, правилом не затрагивается; то же нарушение при 1.0.0
/// отказывается, а дерево без Cargo.lock судится (отказ закрыт). 1.0.0 — версия
/// ввода правила (`version::INQUIRY_NO_CODE_SINCE`), она не растёт с выпусками,
/// хотя инструмент уже новее.
#[test]
fn range_judges_only_commits_pinning_the_rule_version() {
    let repo = repo_with_works("inquiry-range-version");
    let base = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();

    repo.write("Cargo.lock", &lock("0.6.0"));
    repo.set_tool_version("0.6.0");
    repo.write("crates/x/src/lib.rs", "pub fn f() {}\n");
    commit_raw(&repo, &message("ADR", &["w-inq"]));
    let run = repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")]);
    assert_eq!(run.code, 0, "{}", run.output());

    repo.write("Cargo.lock", &lock("1.0.0"));
    repo.set_tool_version("1.0.0");
    repo.write("crates/x/src/lib.rs", "pub fn g() {}\n");
    let pinned = commit_raw(&repo, &message("ADR", &["w-inq"]));
    let run = repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "MSG-CHECK REFUSED: 1 of 2",
        "{}",
        run.output()
    );
    assert!(run.stderr.contains(&pinned[..12]), "{}", run.output());

    repo.git(&["rm", "-q", "Cargo.lock"]);
    repo.write("crates/x/src/lib.rs", "pub fn h() {}\n");
    let unlocked = commit_raw(&repo, &message("ADR", &["w-inq"]));
    let run = repo.tool(&["msg-check", "--range", &format!("{pinned}..HEAD")]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains(&unlocked[..12]), "{}", run.output());
    assert!(
        run.stderr.contains("inquiry-lands-code"),
        "{}",
        run.output()
    );
}
