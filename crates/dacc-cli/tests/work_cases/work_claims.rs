//! Захват работы между рабочими копиями (работа w-journal-claims, ADR-57):
//! `work next` и `work land` захватывают работу ссылкой
//! `refs/dacc/claims/<работа>` в общем каталоге git. Журнал у каждой копии
//! свой, поэтому без захвата две копии выдают себе одну и ту же работу.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::path::{Path, PathBuf};

/// Репозиторий с работами w-001 и w-002 открытого среза, минимальным крейтом
/// для полного яруса и пропускной способностью проверки `capacity`.
fn planned_repo(name: &str, capacity: usize) -> TempRepo {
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
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(
        "doc/admission/a-agent.rs",
        "dacc_work::admission!(\"a-agent\",\n    identity: Identity::Agent { name: NonEmptyStr::new(\"тест\"), model: NonEmptyStr::new(\"модель\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
    );
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    // Настройка калитки крейта-пробы сохраняется, ёмкость дописывается.
    repo.write(
        "dacc.toml",
        &format!("doctest_floor = \"0\"\nverification_capacity = \"{capacity}\"\n"),
    );
    repo.set_executor("a-agent");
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

/// Связанная рабочая копия рядом с деревом репозитория.
fn worktree(repo: &TempRepo, name: &str) -> PathBuf {
    let path = repo.beside(name);
    repo.git(&[
        "worktree",
        "add",
        "-q",
        path.to_str().expect("путь в UTF-8"),
        "-b",
        name,
    ]);
    path
}

/// Содержимое захвата работы; `None` — работа не захвачена.
fn claim_of(repo: &TempRepo, work: &str) -> Option<String> {
    let name = format!("refs/dacc/claims/{work}");
    let oid = repo.git(&["for-each-ref", "--format=%(objectname)", &name]);
    let oid = oid.trim();
    (!oid.is_empty()).then(|| repo.git(&["cat-file", "blob", oid]))
}

/// Корень рабочей копии глазами git — то, что записывает захват.
fn toplevel(dir: &Path) -> String {
    let out = common::clean("git")
        .current_dir(dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .expect("git не запустился");
    String::from_utf8_lossy(&out.stdout).trim_end().to_owned()
}

/// Работа, захваченная одной копией, не выдаётся другой: вторая копия берёт
/// следующую работу.
#[test]
fn next_in_another_worktree_skips_the_claimed_work() {
    let repo = planned_repo("claims-skip", 2);
    let tree = worktree(&repo, "wt-skip");

    let first = repo.tool(&["work", "next"]);
    assert_eq!(first.code, 0, "{}", first.output());
    assert!(
        first.stdout.contains("work w-001 taken"),
        "{}",
        first.output()
    );

    let second = repo.tool_in(&tree, &["work", "next"]);
    assert_eq!(second.code, 0, "{}", second.output());
    assert!(
        second.stdout.contains("work w-002 taken"),
        "{}",
        second.output()
    );
    assert_held_by(claim_of(&repo, "w-002"), &toplevel(&tree));
}

/// Захват чужой копии занимает пропускную способность: при ёмкости 1 вторая
/// копия получает wip-limit и видит захваченную работу.
#[test]
fn a_foreign_claim_counts_against_the_capacity() {
    let repo = planned_repo("claims-capacity", 1);
    let tree = worktree(&repo, "wt-capacity");

    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    let second = repo.tool_in(&tree, &["work", "next"]);
    assert_eq!(second.code, 1, "{}", second.output());
    assert!(second.stdout.contains("wip-limit"), "{}", second.output());
    assert!(second.stdout.contains("w-001"), "{}", second.output());
    assert_eq!(claim_of(&repo, "w-002"), None);
}

/// Приземление и отказ от работы, захваченной другой копией, отвергаются
/// кодом work-claimed, который называет копию-владельца.
#[test]
fn land_and_drop_refuse_a_work_claimed_by_another_worktree() {
    let repo = planned_repo("claims-refuse", 2);
    let tree = worktree(&repo, "wt-refuse");
    assert_eq!(repo.tool(&["work", "next"]).code, 0);

    let owner = toplevel(&repo.root);
    for args in [
        &["work", "land", "w-001"][..],
        &["work", "drop", "w-001", "--reason", "не нужна"][..],
    ] {
        let run = repo.tool_in(&tree, args);
        assert_eq!(run.code, 1, "{}", run.output());
        assert!(run.stdout.contains("work-claimed"), "{}", run.output());
        assert!(run.stdout.contains(&owner), "{}", run.output());
    }
    // Отказ не снимает чужой захват.
    assert!(claim_of(&repo, "w-001").is_some());
}

/// Отказ от работы снимает захват владельца.
#[test]
fn drop_releases_the_claim() {
    let repo = planned_repo("claims-drop", 1);
    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    assert!(claim_of(&repo, "w-001").is_some());

    let run = repo.tool(&["work", "drop", "w-001", "--reason", "не нужна"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(claim_of(&repo, "w-001"), None);
}

/// Приземление снимает захват владельца.
#[test]
fn land_releases_the_claim() {
    let repo = planned_repo("claims-land", 1);
    assert_eq!(repo.tool(&["work", "next"]).code, 0);
    assert!(claim_of(&repo, "w-001").is_some());

    let run = repo.tool(&["work", "land", "w-001"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(claim_of(&repo, "w-001"), None);
}

/// Захват копии, которой больше нет в `git worktree list`, свободен: другая
/// копия перехватывает его атомарно.
#[test]
fn a_claim_of_a_removed_worktree_is_taken_over() {
    let repo = planned_repo("claims-stale", 1);
    let tree = worktree(&repo, "wt-stale");

    let first = repo.tool_in(&tree, &["work", "next"]);
    assert_eq!(first.code, 0, "{}", first.output());
    assert!(
        first.stdout.contains("work w-001 taken"),
        "{}",
        first.output()
    );
    repo.git(&[
        "worktree",
        "remove",
        "--force",
        tree.to_str().expect("UTF-8"),
    ]);
    assert!(claim_of(&repo, "w-001").is_some());

    let second = repo.tool(&["work", "next"]);
    assert_eq!(second.code, 0, "{}", second.output());
    assert!(
        second.stdout.contains("work w-001 taken"),
        "{}",
        second.output()
    );
    assert_held_by(claim_of(&repo, "w-001"), &toplevel(&repo.root));
}

/// Захват называет владельца и время захвата: `worktree=<корень>` и
/// `claimed_at=<время журнала>` — по строке.
fn assert_held_by(claim: Option<String>, owner: &str) {
    let claim = claim.expect("захват есть");
    let head = format!("worktree={owner}\nclaimed_at=");
    let time = claim.strip_prefix(&head).unwrap_or_else(|| {
        panic!("захват не называет владельца {owner} и время захвата: {claim:?}")
    });
    let time = time
        .strip_suffix('\n')
        .expect("строка заканчивается переводом");
    assert_eq!(time.len(), 20, "{claim:?}");
    assert!(
        time.ends_with('Z') && time.as_bytes()[10] == b'T',
        "{claim:?}"
    );
}

/// Время захвата — время события started, записанного той же командой: одно
/// значение, не два замера часов. Метрики потока читают его из захвата.
#[test]
fn the_claim_carries_the_time_of_the_started_event() {
    let repo = planned_repo("claims-time", 2);
    assert_eq!(repo.tool(&["work", "next"]).code, 0);

    let journal = std::fs::read_to_string(repo.path("doc/journal.toml")).expect("журнал");
    let at = journal
        .lines()
        .find_map(|line| line.strip_prefix("at = \""))
        .expect("событие started")
        .trim_end_matches('"');
    let claim = claim_of(&repo, "w-001").expect("захват");
    assert_eq!(
        claim,
        format!("worktree={}\nclaimed_at={at}\n", toplevel(&repo.root))
    );
}

/// Захват прежнего формата — без времени — читается: он держит работу, его
/// чужая копия обходит, а метрики называют время захвата неизвестным.
#[test]
fn an_old_claim_without_a_time_stays_readable() {
    let repo = planned_repo("claims-old", 2);
    let tree = worktree(&repo, "wt-old");
    // Захват прежней версии инструмента: одна строка владельца.
    let old = repo.outside("old-claim", &format!("worktree={}\n", toplevel(&repo.root)));
    let oid = repo.git(&["hash-object", "-w", old.to_str().expect("UTF-8")]);
    repo.git(&["update-ref", "refs/dacc/claims/w-001", oid.trim()]);

    // Чужая копия обходит работу, захваченную старым захватом.
    let other = repo.tool_in(&tree, &["work", "next"]);
    assert_eq!(other.code, 0, "{}", other.output());
    assert!(
        other.stdout.contains("work w-002 taken"),
        "{}",
        other.output()
    );

    // Владелец берёт свою работу и оставляет захват как есть.
    let own = repo.tool(&["work", "next"]);
    assert_eq!(own.code, 0, "{}", own.output());
    assert!(own.stdout.contains("work w-001 taken"), "{}", own.output());
    assert_eq!(
        claim_of(&repo, "w-001"),
        Some(format!("worktree={}\n", toplevel(&repo.root)))
    );

    let run = repo.tool(&["metrics", "--format", "json"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.stdout.contains(
            "{\"work\":\"w-001\",\"state\":\"started\",\"worktree\":null,\"claimed_at\":null}"
        ),
        "{}",
        run.output()
    );
}
