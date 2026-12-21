//! Гигиена коммита: git и проверка сообщения одинаково понимают комментарий,
//! значение флага берётся дословно, а «нечего коммитить» имеет свой код
//! возврата, отличный от отказа команды.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};

/// Код возврата `commit`, когда по путям нечего коммитить: отличается от 1 —
/// кода отказа команд work и slice, поэтому вызывающий их не путает.
const NOTHING_TO_COMMIT_EXIT: i32 = 5;

/// Репозиторий с таксономией, работами w-001 и w-002, срезом, профилем
/// допуска и хуком commit-msg.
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
    for (id, title) in [("w-001", "Первая работа"), ("w-002", "Вторая работа")]
    {
        repo.write(
            &format!("doc/work/{id}.rs"),
            &format!(
                "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"{title}\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n"
            ),
        );
    }
    repo.write(
        "doc/admission/a-maintainer.rs",
        "dacc_work::admission!(\"a-maintainer\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"сопровождающий\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    repo.write("doc/journal/README.md", "журнал\n");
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
    repo.set_executor("a-maintainer");
    repo
}

/// `commit -F <сообщение> -- <пути>`.
fn commit(repo: &TempRepo, message: &str, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", message);
    let mut args = vec!["commit", "-F", file.to_str().expect("путь в UTF-8"), "--"];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Строка `#` в начале сообщения не становится темой: проверка отбрасывает
/// комментарий и читает следующую строку, и git обязан отбросить тот же
/// комментарий, а не сохранить его настоящей темой коммита.
#[test]
fn comment_line_never_becomes_the_subject() {
    let repo = planned_repo("hygiene-comment");
    repo.write("new.txt", "new\n");
    let run = commit(
        &repo,
        "# [FIX](cli): x\n[FIX](cli): y\n\nDacc-Work: w-001\n",
        &["new.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    let subject = repo.git(&["log", "-1", "--format=%s"]);
    assert_eq!(subject.trim(), "[FIX](cli): y", "{subject}");
    let body = repo.git(&["log", "-1", "--format=%B"]);
    assert!(
        !body.lines().any(|line| line.starts_with('#')),
        "комментарий уцелел в сообщении: {body}"
    );
}

/// Значение после `--reason` берётся дословно, даже если оно равно имени
/// флага: `--trailer` и `--format` не глотаются разборщиком как флаги.
#[test]
fn flag_value_is_taken_verbatim() {
    let repo = planned_repo("hygiene-verbatim");
    for (id, reason) in [("w-001", "--trailer"), ("w-002", "--format")] {
        let run = repo.tool(&["work", "drop", id, "--reason", reason]);
        assert_eq!(run.code, 0, "{reason}: {}", run.output());
        assert!(
            run.verdict().starts_with("COMMIT OK "),
            "{reason}: {}",
            run.output()
        );
    }
    let journal = repo.git(&["show", "HEAD:doc/journal.toml"]);
    assert!(journal.contains("reason = \"--trailer\""), "{journal}");
    assert!(journal.contains("reason = \"--format\""), "{journal}");
}

/// «Нечего коммитить» — свой код возврата, а не код отказа: `commit` и работа
/// work, делегирующая ему запись события, возвращают его, различимый с
/// отказом самой команды.
#[test]
fn nothing_to_commit_has_its_own_exit_code() {
    let repo = planned_repo("hygiene-nothing");
    let message = "[FEAT](cli): ничего\n\nDacc-Work: w-001\n";
    let run = commit(&repo, message, &["doc"]);
    assert_eq!(run.code, NOTHING_TO_COMMIT_EXIT, "{}", run.output());
    assert!(
        run.verdict().contains("nothing-to-commit"),
        "{}",
        run.output()
    );

    // Отказ самой команды work по-прежнему имеет код 1 и отличается от кода
    // «нечего коммитить».
    let run = repo.tool(&["work", "drop", "w-001", "--reason", "причина"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let run = repo.tool(&["work", "drop", "w-001", "--reason", "ещё раз"]);
    assert_eq!(run.code, 1, "{}", run.output());

    // Запись журнала не попадает в индекс (файл помечен неизменным), и коммит
    // события не находит, что коммитить: код возврата work — тот же, что у
    // commit, и не 1.
    repo.git(&["update-index", "--assume-unchanged", "doc/journal.toml"]);
    let run = repo.tool(&["work", "drop", "w-002", "--reason", "причина"]);
    assert_eq!(run.code, NOTHING_TO_COMMIT_EXIT, "{}", run.output());
    assert!(
        run.output().contains("nothing-to-commit"),
        "{}",
        run.output()
    );
}
