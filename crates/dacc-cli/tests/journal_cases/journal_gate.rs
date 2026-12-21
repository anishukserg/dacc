//! Сценарии журнала в калитке и в pre-commit (решение 15): хэш дерева без
//! журнала, неизменность файлов событий, сверка приземлений с историей и
//! повторное использование доказательства для коммита, меняющего только журнал.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 6 мест на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::fs;

const AT: &str = "2026-09-11T10:00:00Z";

/// Коммит всего рабочего дерева без хуков; возвращает sha.
fn committed(repo: &TempRepo, message: &str) -> String {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", message]);
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Хэш дерева ревизии без журнала — через инструмент.
fn hash(repo: &TempRepo, revision: &str) -> String {
    let run = repo.tool(&["journal", "hash", revision]);
    assert_eq!(run.code, 0, "{}", run.output());
    run.stdout.trim().to_owned()
}

/// Путь и текст события started.
fn started(work: &str) -> (String, String) {
    (
        format!("doc/journal/{work}/20260911T100000Z-started.toml"),
        format!("event = \"started\"\nwork = \"{work}\"\nat = \"{AT}\"\n"),
    )
}

/// Попытка коммита с хуками; весь вывод.
fn attempt(repo: &TempRepo) -> String {
    let output = common::clean("git")
        .current_dir(&repo.root)
        .args(["commit", "-q", "-m", "попытка"])
        .output()
        .expect("git не запустился");
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[dacc_derive::doc_anchor(id = "tree-hash-evidence")]
#[test]
fn tree_hash_ignores_only_the_journal() {
    let repo = TempRepo::new("journal-hash");
    repo.write("a.txt", "a\n");
    let base = committed(&repo, "база");
    let (path, text) = started("w-001");
    repo.write(&path, &text);
    let with_event = committed(&repo, "журнал");
    assert_eq!(hash(&repo, &base), hash(&repo, &with_event));

    repo.write("a.txt", "b\n");
    let changed = committed(&repo, "код");
    assert_ne!(hash(&repo, &with_event), hash(&repo, &changed));
}

#[dacc_derive::doc_anchor(id = "journal-append-only-enforced")]
#[test]
fn committed_event_file_cannot_change_or_disappear() {
    let repo = TempRepo::new("journal-append-only");
    let (path, text) = started("w-001");
    repo.write(&path, &text);
    committed(&repo, "журнал");

    // Контроль: нетронутый журнал проходит шаг, калитка доходит до манифеста.
    let run = repo.tool(&["gate"]);
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );

    repo.write(&path, &text.replace("started", "started "));
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("event file changed"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().starts_with("GATE FAIL: journal differs"),
        "{}",
        run.output()
    );

    fs::remove_file(repo.path(&path)).expect("файл удалён");
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("event file deleted"),
        "{}",
        run.output()
    );
}

#[test]
fn landed_event_must_match_its_commit() {
    let repo = TempRepo::new("journal-landed");
    repo.write("a.txt", "a\n");
    let commit = committed(&repo, "работа");
    let right = hash(&repo, &commit);
    let path = "doc/journal/w-001/20260911T100000Z-landed.toml";
    let landed = |tree: &str, commit: &str| {
        format!(
            "event = \"landed\"\nwork = \"w-001\"\nat = \"{AT}\"\ncommit = \"{commit}\"\ntree = \"{tree}\"\nevidence = \"history\"\n"
        )
    };

    // Контроль: верное приземление проходит шаг.
    repo.write(path, &landed(&right, &commit));
    let run = repo.tool(&["gate"]);
    assert!(
        run.verdict()
            .starts_with("GATE FAIL: no Cargo.toml in the tree"),
        "{}",
        run.output()
    );

    repo.write(path, &landed(&"0".repeat(40), &commit));
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("differs from the event tree"),
        "{}",
        run.output()
    );

    repo.write(path, &landed(&right, &"1".repeat(40)));
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("is not in the repository"),
        "{}",
        run.output()
    );
}

#[test]
fn journal_only_commit_reuses_the_proof_of_its_tree() {
    let repo = TempRepo::new("journal-proof-reuse");
    repo.write("a.txt", "a\n");
    let base = committed(&repo, "база");
    // Доказательство базового дерева — как после прохождения полной калитки.
    let proofs = repo.path(".git/dacc-proofs");
    fs::create_dir_all(&proofs).expect("каталог доказательств");
    fs::write(
        proofs.join(hash(&repo, &base)),
        format!("{AT}\nGATE OK (проба)\n"),
    )
    .expect("доказательство записано");
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);

    let (path, text) = started("w-001");
    repo.write(&path, &text);
    repo.git(&["add", &path]);
    let output = attempt(&repo);
    assert!(
        output.contains("the tree without the journal is already checked"),
        "{output}"
    );
    assert!(
        output.contains("GATE FAIL: no doc/Cargo.toml in the tree"),
        "{output}"
    );

    // Контроль: изменение вне журнала — полная калитка.
    repo.write("a.txt", "b\n");
    repo.git(&["add", "a.txt"]);
    let output = attempt(&repo);
    assert!(!output.contains("already checked"), "{output}");
    assert!(
        output.contains("GATE FAIL: no Cargo.toml in the tree"),
        "{output}"
    );
}

/// Шаг journal хэширует файлы событий одним `git hash-object --stdin-paths`:
/// ответ на 4000 файлов — около 164 КБ, больше буфера pipe в 64 КБ. Прежний код
/// писал весь список путей до чтения ответа, git и калитка ждали друг друга, и
/// калитка висела без вердикта (работа w-gate-hash-pipe). Один файл события
/// изменён после коммита: калитка обязана дойти до хэшей и по ответу git на
/// 4000 путей назвать именно этот файл, и только его.
#[test]
fn many_event_files_do_not_hang_the_journal_step() {
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let repo = TempRepo::new("journal-many-events");
    for n in 0..4000 {
        let (path, text) = started(&format!("w-{n:05}"));
        repo.write(&path, &text);
    }
    committed(&repo, "журнал");
    // Файл из середины списка: сопоставление ответа с путями проверяется на
    // позиции, до которой ответ git заведомо больше буфера pipe.
    let (changed, text) = started("w-02731");
    repo.write(&changed, &format!("{text}\n"));

    // Вывод — в файлы, а не в pipe: ждать здесь можно только саму калитку.
    let out = repo.root.with_extension("gate.out");
    let mut child = common::clean(common::BIN)
        .current_dir(&repo.root)
        .arg("gate")
        .stdin(Stdio::null())
        .stdout(fs::File::create(&out).expect("файл вывода"))
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .expect("инструмент не запустился");
    let deadline = Instant::now() + Duration::from_secs(60);
    while child.try_wait().expect("ожидание калитки").is_none() {
        if Instant::now() > deadline {
            common::fake_cargo::kill_group(&mut child);
            panic!("калитка не ответила за 60 с: хэши журнала ждут чтения ответа git");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let stdout = fs::read_to_string(&out).expect("вывод калитки");
    let _ = fs::remove_file(&out);
    let marks: Vec<&str> = stdout
        .lines()
        .filter(|line| line.contains("event file changed"))
        .collect();
    assert_eq!(
        marks,
        [format!("  journal: {changed}: event file changed")],
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .any(|line| line.starts_with("GATE FAIL: journal differs")),
        "{stdout}"
    );
}
