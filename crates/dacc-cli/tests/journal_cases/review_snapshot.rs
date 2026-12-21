//! Снимок для проверки (работа w-review-snapshot-ref): `review snapshot
//! <w-slug>` фиксирует рабочее дерево коммитом поверх HEAD и держит его ссылкой
//! `refs/dacc/reviewed/<w-slug>`. Прежний `git stash create` оставлял висячий
//! коммит, который сборка мусора могла удалить до приземления, и проверка,
//! названная его хэшем, становилась review-stale не по вине кода. Снимок — для
//! чтения: он вне истории ветки, и проверка, называющая его, не приземляется
//! (`review-not-durable`, ADR-2026-079); ответ команды говорит это прямо.
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::done_support;
use crate::work_support;

use common::json::{parse, Json};
use common::{Run, TempRepo};
use done_support::*;
use std::fs;
use work_support::*;

/// Каталог ссылок снимков в общем хранилище git.
const REVIEWED: &str = "refs/dacc/reviewed";

/// Значение ссылки снимка работы; `None` — ссылки нет.
fn ref_of(repo: &TempRepo, work: &str) -> Option<String> {
    let name = format!("{REVIEWED}/{work}");
    let out = repo.git(&["for-each-ref", "--format=%(objectname)", &name]);
    let sha = out.trim();
    (!sha.is_empty()).then(|| sha.to_owned())
}

/// Снимок работы: вердикт `SNAPSHOT OK <sha>`; возвращает полный sha.
fn snapshot(repo: &TempRepo, work: &str) -> String {
    let run = repo.tool(&["review", "snapshot", work]);
    assert_eq!(run.code, 0, "{}", run.output());
    let sha = run
        .verdict()
        .strip_prefix("SNAPSHOT OK ")
        .unwrap_or_else(|| panic!("не вердикт снимка: {}", run.output()));
    assert_eq!(sha.len(), 40, "хэш не полный: {}", run.output());
    sha.to_owned()
}

/// Коммит есть в хранилище объектов.
fn exists(repo: &TempRepo, sha: &str) -> bool {
    let object = format!("{sha}^{{commit}}");
    repo.git_code(&["cat-file", "-e", &object]) == 0
}

/// Родитель коммита.
fn parent_of(repo: &TempRepo, sha: &str) -> String {
    repo.git(&["rev-parse", &format!("{sha}^")])
        .trim()
        .to_owned()
}

/// Репозиторий плана с грязным деревом: правка отслеживаемого файла, удаление
/// отслеживаемого, неотслеживаемый файл и игнорируемый.
fn dirty_repo(name: &str) -> TempRepo {
    let repo = planned_repo(name);
    repo.write(".gitignore", "ignored.log\n");
    repo.write("old.txt", "прежний\n");
    repo.commit_work("[CHORE](cli): игнор и старый файл", "w-001");
    repo.write("doc/journal/README.md", "журнал\n\nправка автора\n");
    fs::remove_file(repo.path("old.txt")).expect("файл удалён");
    repo.write("notes.txt", "заметка\n");
    repo.write("ignored.log", "мусор\n");
    repo
}

/// Красный до: снимок переживает `git gc --prune=now`, а висячий коммит
/// `git stash create` — нет.
#[test]
fn a_snapshot_survives_gc_where_a_stash_create_commit_does_not() {
    let repo = dirty_repo("review-snapshot-gc");
    // Прежний способ автора: висячий коммит без ссылки.
    let stash = repo.git(&["stash", "create"]).trim().to_owned();
    assert_eq!(stash.len(), 40, "stash create ничего не создал");
    assert!(exists(&repo, &stash));

    let sha = snapshot(&repo, "w-001");
    assert_ne!(sha, stash);
    repo.git(&["gc", "-q", "--prune=now"]);

    assert!(!exists(&repo, &stash), "висячий коммит пережил gc");
    assert!(exists(&repo, &sha), "снимок удалён сборкой мусора");
    assert_eq!(ref_of(&repo, "w-001").as_deref(), Some(sha.as_str()));
    // Дерево снимка читается целиком и после сборки мусора.
    assert_eq!(
        repo.git(&["show", &format!("{sha}:notes.txt")]),
        "заметка\n"
    );
}

/// Снимок — рабочее дерево поверх HEAD: правки, неотслеживаемые файлы и
/// удаления; игнорируемое не входит; HEAD не сдвигается.
#[test]
fn a_snapshot_is_the_working_tree_on_top_of_head() {
    let repo = dirty_repo("review-snapshot-tree");
    let before = head(&repo);
    let count = commits(&repo);

    let sha = snapshot(&repo, "w-001");

    assert_eq!(parent_of(&repo, &sha), before, "родитель снимка не HEAD");
    let listing = repo.git(&["ls-tree", "-r", "--name-only", &sha]);
    let names: Vec<&str> = listing.lines().collect();
    assert!(names.contains(&"notes.txt"), "{names:?}");
    assert!(!names.contains(&"ignored.log"), "{names:?}");
    assert!(
        !names.contains(&"old.txt"),
        "удаление не отражено: {names:?}"
    );
    assert_eq!(
        repo.git(&["show", &format!("{sha}:doc/journal/README.md")]),
        "журнал\n\nправка автора\n"
    );
    assert_eq!(head(&repo), before, "HEAD сдвинулся");
    assert_eq!(commits(&repo), count, "в ветке появился коммит");
}

/// Состояние дерева и индекса, видимое без обновления индекса самим git.
#[derive(Debug, PartialEq)]
struct Tree {
    index: Vec<u8>,
    staged: String,
    untracked: String,
    files: Vec<Option<String>>,
}

fn tree_of(repo: &TempRepo) -> Tree {
    let files = [
        "doc/journal/README.md",
        "staged.txt",
        "notes.txt",
        "ignored.log",
        "old.txt",
    ];
    Tree {
        index: fs::read(repo.path(".git/index")).expect("индекс записан"),
        staged: repo.git(&["ls-files", "--stage"]),
        untracked: repo.git(&["ls-files", "--others", "--exclude-standard"]),
        files: files
            .iter()
            .map(|file| fs::read_to_string(repo.path(file)).ok())
            .collect(),
    }
}

/// Индекс (байты файла), рабочее дерево и список stash не меняются; временный
/// индекс снимка не остаётся в каталоге git.
#[test]
fn the_command_leaves_the_index_and_the_working_tree_alone() {
    let repo = dirty_repo("review-snapshot-untouched");
    repo.write("staged.txt", "в индексе\n");
    repo.git(&["add", "staged.txt"]);
    let before = tree_of(&repo);

    snapshot(&repo, "w-001");

    assert_eq!(tree_of(&repo), before);
    assert!(repo.git(&["stash", "list"]).is_empty());
    let leftovers: Vec<String> = fs::read_dir(repo.path(".git"))
        .expect("каталог git")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("review"))
        .collect();
    assert_eq!(leftovers, Vec::<String>::new());
}

/// Повторный вызов заменяет ссылку; ссылка одна на работу.
#[test]
fn rerunning_replaces_the_ref() {
    let repo = dirty_repo("review-snapshot-replace");
    let first = snapshot(&repo, "w-001");
    repo.write("notes.txt", "заметка, вторая редакция\n");
    let second = snapshot(&repo, "w-001");

    assert_ne!(first, second);
    assert_eq!(ref_of(&repo, "w-001").as_deref(), Some(second.as_str()));
    assert_eq!(parent_of(&repo, &second), head(&repo));
    assert_eq!(repo.git(&["for-each-ref", REVIEWED]).lines().count(), 1);
}

/// Чистое дерево даёт снимок с деревом HEAD: проверенный коммит фиксируется и
/// без правок.
#[test]
fn a_clean_tree_snapshots_to_the_tree_of_head() {
    let repo = planned_repo("review-snapshot-clean");
    let sha = snapshot(&repo, "w-002");
    assert_eq!(
        repo.git(&["rev-parse", &format!("{sha}^{{tree}}")]),
        repo.git(&["rev-parse", "HEAD^{tree}"])
    );
    assert_eq!(parent_of(&repo, &sha), head(&repo));
}

/// Текстовый ответ: ссылка с полным хэшем и родителем, `next:` для проверяющего
/// и вердикт последней строкой.
#[test]
fn the_text_answer_names_the_ref_the_reviewer_step_and_the_verdict() {
    let repo = dirty_repo("review-snapshot-text");
    let run = repo.tool(&["review", "snapshot", "w-001"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let sha = ref_of(&repo, "w-001").expect("ссылка записана");
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{}", run.output());
    assert_eq!(
        lines[0],
        format!("ref: {REVIEWED}/w-001 -> {sha} (parent {})", head(&repo))
    );
    assert!(lines[1].starts_with("next: "), "{}", run.output());
    // Снимок — для чтения: шаг называет его висячим и приземлиться не могущим и
    // отсылает к коммиту содержания (ADR-2026-079), а не к самому снимку.
    for part in [
        format!("git show {sha}").as_str(),
        "the snapshot is dangling and cannot be landed",
        "commit the content and have the review! name that commit (the tree is the same)",
        "cargo dacc work done w-001 -m",
    ] {
        assert!(lines[1].contains(part), "нет {part}: {}", run.output());
    }
    assert!(
        !lines[1].contains(&format!("CommitSha::new(\"{sha}\")")),
        "шаг не предлагает назвать снимок: {}",
        run.output()
    );
    assert_eq!(lines[2], format!("SNAPSHOT OK {sha}"));
}

/// Машинный ответ — один исход с данными снимка и следующим шагом.
#[test]
fn json_answers_with_one_outcome_carrying_the_snapshot() {
    let repo = dirty_repo("review-snapshot-json");
    let run = repo.tool(&["review", "snapshot", "w-001", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.stdout.lines().count(), 1, "{}", run.output());
    let outcome = parse(run.verdict());
    assert_eq!(outcome.get("schema").text(), "dacc-outcome");
    assert_eq!(outcome.get("command").text(), "review snapshot");
    assert_eq!(*outcome.get("ok"), Json::Bool(true));
    let sha = ref_of(&repo, "w-001").expect("ссылка записана");
    let data = outcome.get("data").get("snapshot");
    assert_eq!(data.get("work").text(), "w-001");
    assert_eq!(data.get("sha").text(), sha);
    assert_eq!(data.get("ref").text(), format!("{REVIEWED}/w-001"));
    assert_eq!(data.get("parent").text(), head(&repo));
    assert!(
        outcome.get("next").text().contains(&sha),
        "{}",
        run.output()
    );

    let refused = repo.tool(&["review", "snapshot", "w-999", "--format", "json"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    let last = parse(refused.verdict());
    assert_eq!(last.get("verdict").text(), "REFUSED");
    assert_eq!(last.get("code").text(), "work-not-in-plan");
}

/// Приземление `work done` снимает ссылку приземлённой работы, чужие остаются.
#[test]
fn work_done_removes_the_ref_of_the_landed_work_only() {
    let repo = done_repo("review-snapshot-done");
    feature(&repo);
    snapshot(&repo, "w-002");
    let other = snapshot(&repo, "w-003");

    let run = done(
        &repo,
        "w-002",
        &[
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    );
    assert_ok(&run);

    assert_eq!(ref_of(&repo, "w-002"), None, "{}", run.output());
    assert_eq!(ref_of(&repo, "w-003"), Some(other));
}

/// `work land` снимает ссылку, а `commit` до него — нет: снимок живёт, пока
/// работа не приземлена.
#[test]
fn work_land_removes_the_ref_and_commit_does_not() {
    let repo = done_repo("review-snapshot-land");
    feature(&repo);
    snapshot(&repo, "w-002");
    assert_ok(&repo.tool(&[
        "commit",
        "-m",
        "[FEAT](cli): значение",
        "-m",
        "Dacc-Work: w-002",
        "--",
        "src/lib.rs",
        "tests/value.rs",
    ]));
    assert!(ref_of(&repo, "w-002").is_some(), "коммит снял ссылку");

    assert_ok(&repo.tool(&["work", "land", "w-002"]));
    assert_eq!(ref_of(&repo, "w-002"), None);
}

/// `work drop` снимает ссылку брошенной работы, чужие остаются.
#[test]
fn work_drop_removes_the_ref() {
    let repo = planned_repo("review-snapshot-drop");
    snapshot(&repo, "w-001");
    snapshot(&repo, "w-002");

    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "замещена"]));

    assert_eq!(ref_of(&repo, "w-002"), None);
    assert!(ref_of(&repo, "w-001").is_some());
}

/// Раздел status: работы с ожидающим снимком; завершённая работа с оставшейся
/// ссылкой не ожидает проверки.
#[test]
fn status_lists_the_works_with_a_pending_snapshot() {
    let repo = planned_repo("review-snapshot-status");
    let clean = repo.tool(&["status"]);
    assert_eq!(clean.verdict(), "STATUS OK (clean)", "{}", clean.output());
    assert!(
        clean.stdout.contains("review snapshots: none\n"),
        "{}",
        clean.output()
    );

    let sha = snapshot(&repo, "w-001");
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains("review snapshots:\n"),
        "{}",
        run.output()
    );
    assert!(
        run.stdout
            .contains(&format!("w-001 snapshot {}", &sha[..12])),
        "{}",
        run.output()
    );
    assert_eq!(run.verdict(), "STATUS OK (1 items)", "{}", run.output());
    let json = repo.tool(&["status", "--format", "json"]);
    let status = parse(json.stdout.trim());
    let listed = status.get("review_snapshots").list();
    assert_eq!(listed.len(), 1, "{}", json.output());
    assert_eq!(listed[0].get("id").text(), "w-001");
    assert_eq!(listed[0].get("sha").text(), sha);
    assert_eq!(
        *status.get("more").get("review_snapshots"),
        Json::Number("0".to_owned())
    );

    // Брошенная работа с оставшейся ссылкой — не ожидающая проверки.
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "замещена"]));
    repo.git(&["update-ref", &format!("{REVIEWED}/w-002"), &sha]);
    let after = repo.tool(&["status"]);
    assert!(!after.stdout.contains("w-002"), "{}", after.output());
    assert_eq!(after.verdict(), "STATUS OK (1 items)", "{}", after.output());
}

/// Отказы называют причину и код и не оставляют ссылок.
#[test]
fn refusals_name_the_cause_and_leave_no_ref() {
    let repo = planned_repo("review-snapshot-refusals");
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "замещена"]));
    let cases: [(&[&str], i32, &str); 6] = [
        (&["review", "snapshot", "w-999"], 1, "[work-not-in-plan]"),
        (&["review", "snapshot", "w-002"], 1, "[work-stage-invalid]"),
        (&["review", "snapshot", "x-1"], 2, "[not-work-id]"),
        (&["review"], 2, "[usage]"),
        (&["review", "snapshot"], 2, "[usage]"),
        (&["review", "snapshot", "w-001", "w-002"], 2, "[usage]"),
    ];
    for (args, code, tail) in cases {
        let run = repo.tool(args);
        assert_eq!(run.code, code, "{args:?}: {}", run.output());
        assert!(run.verdict().ends_with(tail), "{args:?}: {}", run.output());
    }
    let flag = repo.tool(&["review", "snapshot", "w-001", "--bogus"]);
    assert_eq!(flag.code, 2, "{}", flag.output());
    assert_eq!(repo.git(&["for-each-ref", REVIEWED]), "");
}

/// Без коммита у снимка нет родителя: отказ с кодом, не паника.
#[test]
fn a_repository_without_commits_is_refused() {
    let repo = TempRepo::new("review-snapshot-unborn");
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    let run: Run = repo.tool(&["review", "snapshot", "w-001"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().ends_with("[snapshot-not-written]"),
        "{}",
        run.output()
    );
    assert!(run.verdict().contains("HEAD"), "{}", run.output());
}

/// Вложенный репозиторий записался бы в снимок ссылкой на чужой коммит:
/// отказ, как у `commit` и `work done`.
#[test]
fn a_nested_repository_is_refused() {
    let repo = dirty_repo("review-snapshot-nested");
    let inner = repo.path("vendor/inner");
    fs::create_dir_all(&inner).expect("каталог вложенного репозитория");
    fs::write(inner.join("lib.txt"), "чужое\n").expect("файл вложенного репозитория");
    for args in [
        &["init", "-q"][..],
        &["add", "-A"],
        &[
            "-c",
            "user.name=inner",
            "-c",
            "user.email=inner@localhost",
            "commit",
            "-q",
            "-m",
            "чужой коммит",
        ],
    ] {
        let status = common::clean("git")
            .current_dir(&inner)
            .args(args)
            .status()
            .expect("git запущен");
        assert!(status.success(), "{args:?}");
    }

    let run = repo.tool(&["review", "snapshot", "w-001"]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().ends_with("[nested-repository]"),
        "{}",
        run.output()
    );
    assert!(run.verdict().contains("vendor/inner"), "{}", run.output());
    assert_eq!(ref_of(&repo, "w-001"), None);
}
