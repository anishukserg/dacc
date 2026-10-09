//! Эргономика `cargo dacc commit`: сообщение флагом `-m`, пути по умолчанию —
//! изменённые отслеживаемые файлы, отказ для вложенного репозитория (ADR-2026-064).

mod common;

use common::{Run, TempRepo};

/// Репозиторий с таксономией, работой w-001, срезом и хуком commit-msg; в нём
/// отслеживаются `tracked.txt` и `gone.txt`.
fn planned_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write("tracked.txt", "one\n");
    repo.write("gone.txt", "bye\n");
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
        "Dacc-Work: w-001",
    ]);
    repo
}

const SUBJECT: &str = "[FEAT](cli): правка";
const TRAILER: &str = "Dacc-Work: w-001";

/// `commit -m <тема> -m <тело> -m <трейлер> [-- <пути>]`.
fn commit_m(repo: &TempRepo, paths: &[&str]) -> Run {
    let mut args = vec![
        "commit",
        "-m",
        SUBJECT,
        "-m",
        "Тело коммита.",
        "-m",
        TRAILER,
    ];
    if !paths.is_empty() {
        args.push("--");
        args.extend_from_slice(paths);
    }
    repo.tool(&args)
}

fn files_of_head(repo: &TempRepo) -> Vec<String> {
    let mut files: Vec<String> = repo
        .git(&["show", "--name-only", "--format=", "-z", "HEAD"])
        .split('\0')
        .map(|name| name.trim_matches('\n').to_owned())
        .filter(|name| !name.is_empty())
        .collect();
    files.sort();
    files
}

/// Повторяемый `-m` склеивается пустыми строками, как в git.
#[test]
fn repeatable_message_flag_commits() {
    let repo = planned_repo("ergo-message");
    repo.write("tracked.txt", "two\n");
    let run = commit_m(&repo, &["tracked.txt"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    let body = repo.git(&["log", "-1", "--format=%B"]);
    assert_eq!(
        body.trim_end(),
        format!("{SUBJECT}\n\nТело коммита.\n\n{TRAILER}"),
        "{body}"
    );
}

/// Без путей коммитятся все изменённые и удалённые отслеживаемые файлы и ничего
/// неотслеживаемого.
#[test]
fn default_paths_are_modified_and_deleted_tracked_files() {
    let repo = planned_repo("ergo-default");
    repo.write("tracked.txt", "two\n");
    std::fs::remove_file(repo.path("gone.txt")).expect("удаление");
    repo.write("fresh.txt", "new\n");
    let run = commit_m(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        files_of_head(&repo),
        ["gone.txt", "tracked.txt"],
        "{}",
        run.output()
    );
    let status = repo.git(&["status", "--short"]);
    assert!(status.contains("?? fresh.txt"), "{status}");
}

/// Удаление через `git rm` (оно уже в индексе) тоже входит в набор по умолчанию.
#[test]
fn default_paths_include_staged_deletion() {
    let repo = planned_repo("ergo-staged");
    repo.git(&["rm", "-q", "gone.txt"]);
    let run = commit_m(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(files_of_head(&repo), ["gone.txt"], "{}", run.output());
}

/// Неотслеживаемый файл коммитится, только если назван.
#[test]
fn untracked_file_is_committed_only_when_named() {
    let repo = planned_repo("ergo-untracked");
    repo.write("fresh.txt", "new\n");
    let run = commit_m(&repo, &[]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        repo.git(&["status", "--short"]).contains("?? fresh.txt"),
        "файл не должен быть закоммичен"
    );
    let run = commit_m(&repo, &["fresh.txt"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(files_of_head(&repo), ["fresh.txt"]);
}

/// Вложенный репозиторий — отказ с кодом и названием пути, а не gitlink.
#[test]
fn nested_repository_is_refused_when_named() {
    let repo = planned_repo("ergo-nested");
    repo.write("sub/file.txt", "x\n");
    repo.git(&["-C", "sub", "init", "-q"]);
    let before = repo.git(&["rev-parse", "HEAD"]);
    let run = commit_m(&repo, &["sub"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("nested-repository"),
        "{}",
        run.output()
    );
    assert!(run.verdict().contains("sub"), "{}", run.output());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
}

/// Вложенный репозиторий с файлом `.git` (рабочее дерево) тоже распознаётся,
/// в том числе по файлу внутри него.
#[test]
fn nested_repository_with_git_file_is_refused() {
    let repo = planned_repo("ergo-nested-file");
    repo.write("wt/.git", "gitdir: ../elsewhere\n");
    repo.write("wt/a.txt", "x\n");
    let run = commit_m(&repo, &["wt/a.txt"]);
    assert!(
        run.verdict().contains("nested-repository"),
        "{}",
        run.output()
    );
}

/// Вложенный репозиторий, попавший в набор по умолчанию (gitlink в индексе),
/// тоже отказ.
#[test]
fn nested_repository_is_refused_by_default() {
    let repo = planned_repo("ergo-nested-default");
    repo.write("sub/file.txt", "x\n");
    repo.git(&["-C", "sub", "init", "-q"]);
    repo.git(&["-C", "sub", "config", "user.name", "selftest"]);
    repo.git(&["-C", "sub", "config", "user.email", "selftest@localhost"]);
    repo.git(&["-C", "sub", "add", "-A"]);
    repo.git(&["-C", "sub", "commit", "-q", "-m", "init"]);
    repo.git(&["add", "sub"]);
    repo.write("tracked.txt", "two\n");
    let before = repo.git(&["rev-parse", "HEAD"]);
    let run = commit_m(&repo, &[]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("nested-repository"),
        "{}",
        run.output()
    );
    assert!(run.verdict().contains("sub"), "{}", run.output());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
}

/// `-F` работает по-прежнему.
#[test]
fn message_file_still_works() {
    let repo = planned_repo("ergo-file");
    repo.write("tracked.txt", "two\n");
    let file = repo.outside("message.txt", &format!("{SUBJECT}\n\n{TRAILER}\n"));
    let run = repo.tool(&[
        "commit",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "tracked.txt",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(repo.git(&["log", "-1", "--format=%s"]).trim(), SUBJECT);
}

/// `-m` и `-F` вместе — отказ по использованию.
#[test]
fn message_flag_and_file_together_are_refused() {
    let repo = planned_repo("ergo-both");
    repo.write("tracked.txt", "two\n");
    let file = repo.outside("message.txt", &format!("{SUBJECT}\n\n{TRAILER}\n"));
    let run = repo.tool(&[
        "commit",
        "-m",
        SUBJECT,
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "tracked.txt",
    ]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(run.verdict().contains("usage"), "{}", run.output());
}

/// Коммит журнала с путями по умолчанию: изменён только `doc/journal.toml`, а
/// работа начата. Это коммит события, а не содержания работы, поэтому `next:`
/// просит сделать работу, а не приземлить её. Строится по действующему набору
/// путей: от явного набора (пустого) ответ был бы `work land`.
#[test]
fn default_path_journal_commit_asks_to_implement_not_to_land() {
    let repo = planned_repo("ergo-journal");
    repo.write("doc/journal.toml", "");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): журнал", "-m", TRAILER]);
    repo.write(
        "doc/journal.toml",
        "[[events]]\nevent = \"started\"\nwork = \"w-001\"\nat = \"2026-10-09T09:00:00Z\"\n",
    );
    let run = commit_m(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(files_of_head(&repo), ["doc/journal.toml"]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    let next = lines[lines.len() - 2];
    assert!(
        next.starts_with("next: implement w-001"),
        "{}",
        run.output()
    );
}

/// Коммит с путями по умолчанию не теряет контракт ответа: `next:` строится по
/// действующему набору путей и стоит перед вердиктом.
#[test]
fn default_path_commit_names_the_next_step() {
    let repo = planned_repo("ergo-next");
    repo.write("tracked.txt", "two\n");
    let run = commit_m(&repo, &[]);
    assert_eq!(run.code, 0, "{}", run.output());
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    assert_eq!(
        lines[lines.len() - 2],
        "next: cargo dacc work land w-001",
        "{}",
        run.output()
    );
}
