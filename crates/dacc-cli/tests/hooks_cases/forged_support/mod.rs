//! Подставка: репозиторий с приземлением, дописанным в журнал руками мимо хуков
//! (работы w-push-check и w-gate-landing-recheck).
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common::TempRepo;
use crate::recheck_support::{events, forge, profile, tree_of};
use crate::work_support::{planned_repo, with_parent};

fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Репозиторий с коммитом работы w-002 и коммитом журнала, дописавшим
/// приземление этой работы руками мимо хуков. Крейта нет: шаг зависимостей
/// назван невыполненным. `pin` — версия dacc-work в Cargo.lock дерева.
/// Возвращает репозиторий, опору диапазона и вершину.
pub fn forged_landing(name: &str, executor: &str, pin: Option<&str>) -> (TempRepo, String, String) {
    let repo = planned_repo(name);
    repo.write(
        "doc/admission/a-nolanding.rs",
        &profile("a-nolanding", false, false),
    );
    // Профиль входит в корневой коммит: выдача после корня должна быть
    // приземлена, а в корне права — начало истории.
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);
    with_parent(&repo);
    let base = head(&repo);
    repo.write("feature.txt", "значение\n");
    if let Some(version) = pin {
        repo.write(
            "Cargo.lock",
            &format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n"),
        );
    }
    repo.commit_work("[FEAT](cli): значение", "w-002");
    let commit = head(&repo);
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &events("w-002", executor, &commit, &tree, Some(executor)),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[PLAN](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let tip = head(&repo);
    (repo, base, tip)
}
