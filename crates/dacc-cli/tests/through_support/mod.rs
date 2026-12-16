//! Общие помощники сценариев границы привязки ревью (ADR-2026-080, работа
//! w-review-binding-through): приземления по висячим снимкам, ключ в `dacc.toml`,
//! приземление границы командой и пересмотр диапазона.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(
    clippy::missing_assert_message,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::needless_pass_by_value,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(elided_lifetimes_in_paths, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 13 мест на 2026-12-15")]

use crate::common::{Run, TempRepo};
use crate::done_support::*;
use crate::independence_support::*;
use crate::recheck_support::*;

/// Две Crate-работы с приземлениями по снимкам и работа w-002 без радиуса,
/// которой приземляется сама граница.
pub fn repo(name: &str) -> TempRepo {
    let repo = recheck_repo(
        name,
        &[
            ("w-010", Some("Crate")),
            ("w-011", Some("Crate")),
            ("w-012", Some("Crate")),
            ("w-020", None),
        ],
    );
    crate::work_support::ignore_probe_build(&repo);
    repo
}

/// Ревью приземления, записанного мимо хуков.
pub enum Review<'a> {
    /// Ревью называет висячий снимок; состояния находок.
    Dangling(&'a [&'a str]),
    /// Ревью без поля `reviewed`.
    Unbound,
    /// Ревью нет.
    Missing,
}

/// Приземление Crate-работы `work`, записанное в журнал мимо хуков (как его
/// видит пересмотр на чистом клоне); событие landed вносит отдельный коммит
/// журнала. Возвращает этот коммит.
pub fn landing(repo: &TempRepo, work: &str, executor: &str, review: Review) -> String {
    start(repo, work, "a-opus");
    repo.write(&format!("notes-{work}.txt"), "содержание\n");
    let slug = format!("v-{work}");
    match review {
        Review::Dangling(states) => {
            let dangling = dangling_snapshot(repo);
            add_review_naming(repo, &slug, work, "a-sonnet", states, &dangling);
        }
        Review::Unbound => {
            let path = format!("doc/review/{slug}.rs");
            let text = review_text(
                &slug,
                work,
                &profile_reviewer("a-sonnet"),
                &[RESOLVED],
                None,
            );
            repo.write(&path, &text);
            commit_only(repo, &path, "[PLAN](cli): проверка работы", "w-001");
        }
        Review::Missing => {}
    }
    repo.commit_work("[FEAT](cli): значение", work);
    let (commit, tree) = (head(repo), tree_of(repo, "HEAD"));
    forge(repo, &events(work, executor, &commit, &tree, None));
    journal_commit(repo);
    head(repo)
}

/// Коммит журнала, дописанного руками, мимо хуков.
pub fn journal_commit(repo: &TempRepo) {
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
}

/// Приземление по висячему снимку: ревью называет коммит вне истории.
pub fn stale_landing(repo: &TempRepo, work: &str, executor: &str, states: &[&str]) -> String {
    landing(repo, work, executor, Review::Dangling(states))
}

pub fn through_text(boundary: &str) -> String {
    format!("doctest_floor = \"0\"\nreview_binding_through = \"{boundary}\"\n")
}

/// Коммит работы `work` с текстом `dacc.toml`; трейлер причины ослабления назван.
pub fn commit_toml(repo: &TempRepo, text: &str, work: &str) -> String {
    repo.write("dacc.toml", text);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): граница",
        "-m",
        &format!("Dacc-Work: {work}\nDacc-Loosen: граница принята владельцем"),
    ]);
    head(repo)
}

/// Коммит работы w-002, который вводит или переносит границу.
pub fn declare(repo: &TempRepo, boundary: &str) -> String {
    commit_toml(repo, &through_text(boundary), "w-002")
}

/// Приземление `work` командой `work done` без путей под профилем `executor`.
pub fn land_work(repo: &TempRepo, work: &str, executor: &str) -> Run {
    repo.tool_env(
        &["work", "done", work, "-m", "[CHORE](cli): граница"],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Приземление w-002.
pub fn land_boundary(repo: &TempRepo, executor: &str) -> Run {
    land_work(repo, "w-002", executor)
}

pub fn range_gate(repo: &TempRepo, base: &str) -> Run {
    repo.tool(&["gate", "--journal-only", "--base", base, "--at", "HEAD"])
}

/// Граница введена и приземлена держателем loosen: профиль a-loosener.
pub fn boundary_in_force(repo: &TempRepo, boundary: &str) {
    declare(repo, boundary);
    crate::work_support::assert_ok(&land_boundary(repo, "a-loosener"));
}

/// Диапазон со слиянием, которое само вносит ключ (разрешение конфликта в
/// `dacc.toml`); хук слияний ослабления не судит. Возвращает репозиторий и начало
/// диапазона; ключ называет коммит журнала приземления по снимку.
pub fn evil_merge(name: &str) -> (TempRepo, String) {
    let repo = repo(name);
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    let main = repo
        .git(&["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned();
    let comment = |side: &str| format!("doctest_floor = \"0\"\n# {side}\n");
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("dacc.toml", &comment("сторона"));
    repo.commit_work("[CHORE](cli): сторона", "w-001");
    repo.git(&["checkout", "-q", &main]);
    repo.write("dacc.toml", &comment("основная"));
    repo.commit_work("[CHORE](cli): основная", "w-001");
    assert_ne!(
        repo.git_code(&["merge", "--no-commit", "--no-ff", "side"]),
        0
    );
    repo.write("dacc.toml", &through_text(&journal));
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        "Dacc-Work: w-001",
    ]);
    (repo, base)
}
