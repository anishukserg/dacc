//! Сценарии pre-commit (решение 8): калитка проверяет дерево коммита, а не
//! рабочее дерево, а выгрузка дерева сохраняет неизменённые файлы и убирает
//! удалённые.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;

use common::TempRepo;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Репозиторий с хуком pre-commit, вызывающим инструмент, и списком внешних
/// имён.
fn repo_with_pre_commit(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.executable(
        "hooks/pre-commit",
        &format!("#!/bin/sh\nexec '{}' hook pre-commit\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n").expect("список записан");
    repo
}

/// Попытка коммита; возвращает последнюю строку калитки из вывода хука.
fn attempt(repo: &TempRepo) -> String {
    let output = common::clean("git")
        .current_dir(&repo.root)
        .args(["commit", "-q", "-m", "попытка"])
        .output()
        .expect("git не запустился");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    text.lines()
        .rev()
        .find(|line| line.starts_with("GATE "))
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn gate_sees_the_commit_tree_not_the_working_tree() {
    let repo = repo_with_pre_commit("pre-commit-tree");
    repo.write("clean.txt", "чисто\n");
    repo.write("leak.txt", "след ZZVneshniy\n");
    repo.git(&["add", "clean.txt"]);

    // След есть только в рабочем дереве: калитка проходит внешние имена и
    // останавливается на отсутствующем манифесте.
    assert_eq!(
        attempt(&repo),
        "GATE FAIL: no Cargo.toml in the tree — the build does not start [start-error]"
    );

    // Тот же след в индексе — отказ на внешних именах.
    repo.git(&["add", "leak.txt"]);
    assert_eq!(
        attempt(&repo),
        "GATE FAIL: external names in the tree (decision 9) [step-failed]"
    );
}

#[test]
fn exported_tree_keeps_unchanged_files_and_drops_deleted_ones() {
    let repo = repo_with_pre_commit("pre-commit-sync");
    repo.write("kept.txt", "без изменений\n");
    repo.write("gone.txt", "будет удалён\n");
    repo.git(&["add", "-A"]);
    attempt(&repo);

    let tree = repo.path(".git/dacc-gate/tree");
    let kept = tree.join("kept.txt");
    // Время изменения выставляется явно в давнее прошлое: перезапись вернула
    // бы текущее время, и различие не зависит ни от паузы, ни от грубости
    // меток времени файловой системы.
    let marked_at: SystemTime = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    fs::OpenOptions::new()
        .write(true)
        .open(&kept)
        .and_then(|file| file.set_modified(marked_at))
        .expect("метка времени kept.txt выставлена");
    let exported_ino = fs::metadata(&kept).expect("kept.txt выгружен").ino();
    let exported_text = fs::read(&kept).expect("kept.txt читается");
    assert!(tree.join("gone.txt").exists(), "gone.txt не выгружен");

    // Файл добавлен в индекс, но не закоммичен: без -f git rm отказывает.
    repo.git(&["rm", "-q", "-f", "gone.txt"]);
    attempt(&repo);

    let again = fs::metadata(&kept).expect("kept.txt на месте");
    assert_eq!(
        again.modified().expect("время изменения"),
        marked_at,
        "неизменённый файл перезаписан"
    );
    assert_eq!(again.ino(), exported_ino, "неизменённый файл пересоздан");
    assert_eq!(
        fs::read(&kept).expect("kept.txt читается"),
        exported_text,
        "содержимое неизменённого файла изменилось"
    );
    assert!(
        !tree.join("gone.txt").exists(),
        "удалённый файл остался в дереве коммита"
    );
}
