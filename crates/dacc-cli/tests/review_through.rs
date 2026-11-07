//! Граница привязки ревью для истории приземлений (ADR-2026-080, работа
//! w-review-binding-through): настройка `review_binding_through` в `dacc.toml`
//! освобождает приземления, внесённые в журнал до неё, от привязки ревью к
//! дереву (существование коммита, история, деревья), и только когда коммит,
//! который её ввёл, приземлён держателем права loosen. Остальные проверки
//! приземления остаются, новое приземление границей не прощается, а введение
//! и перенос границы вперёд — ослабление храповика.

mod common;
mod done_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::{Run, TempRepo};
use done_support::*;
use independence_support::*;
use recheck_support::*;

/// Две Crate-работы с приземлениями по снимкам и работа w-002 без радиуса,
/// которой приземляется сама граница.
fn repo(name: &str) -> TempRepo {
    recheck_repo(
        name,
        &[
            ("w-010", Some("Crate")),
            ("w-011", Some("Crate")),
            ("w-012", Some("Crate")),
            ("w-020", None),
        ],
    )
}

/// Приземление Crate-работы `work`, записанное в журнал мимо хуков (как его
/// видит пересмотр на чистом клоне): ревью называет висячий снимок, а событие
/// landed вносит отдельный коммит журнала. Возвращает этот коммит.
fn stale_landing(repo: &TempRepo, work: &str, executor: &str, states: &[&str]) -> String {
    start(repo, work, "a-opus");
    repo.write(&format!("notes-{work}.txt"), "содержание\n");
    let dangling = dangling_snapshot(repo);
    let slug = format!("v-{work}");
    add_review_naming(repo, &slug, work, "a-sonnet", states, &dangling);
    repo.commit_work("[FEAT](cli): значение", work);
    let (commit, tree) = (head(repo), tree_of(repo, "HEAD"));
    forge(repo, &events(work, executor, &commit, &tree, None));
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
    head(repo)
}

fn through_text(boundary: &str) -> String {
    format!("doctest_floor = \"0\"\nreview_binding_through = \"{boundary}\"\n")
}

/// Коммит работы `work` с текстом `dacc.toml`; трейлер причины ослабления назван.
fn commit_toml(repo: &TempRepo, text: &str, work: &str) -> String {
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
fn declare(repo: &TempRepo, boundary: &str) -> String {
    commit_toml(repo, &through_text(boundary), "w-002")
}

/// Приземление `work` командой `work done` без путей под профилем `executor`.
fn land_work(repo: &TempRepo, work: &str, executor: &str) -> Run {
    repo.tool_env(
        &["work", "done", work, "-m", "[CHORE](cli): граница"],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Приземление w-002.
fn land_boundary(repo: &TempRepo, executor: &str) -> Run {
    land_work(repo, "w-002", executor)
}

fn range_gate(repo: &TempRepo, base: &str) -> Run {
    repo.tool(&["gate", "--journal-only", "--base", base, "--at", "HEAD"])
}

/// Граница введена и приземлена держателем loosen: профиль a-loosener.
fn boundary_in_force(repo: &TempRepo, boundary: &str) {
    declare(repo, boundary);
    work_support::assert_ok(&land_boundary(repo, "a-loosener"));
}

/// Одно: приземление до границы с висячим ревью проходит пересмотр, когда
/// граница приземлена держателем loosen. Контроль: без приземлённой границы тот
/// же диапазон отказывает.
#[test]
fn a_landed_boundary_closes_a_landing_with_a_dangling_review() {
    let repo = repo("through-closes");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    assert_rechecked(&range_gate(&repo, &base), "review-not-durable");

    boundary_in_force(&repo, &journal);
    assert_passes(&range_gate(&repo, &base));
}

/// Граница, чей коммит не приземлён, ничего не прощает: пересмотр отказывает,
/// как без неё, и называет, почему граница не применена. Граница, которую
/// приземлил профиль без права loosen, тоже: приземление отказано, граница не в
/// силе.
#[test]
fn an_unlanded_boundary_does_not_close_the_history() {
    let repo = repo("through-unlanded");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    declare(&repo, &journal);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(run.stdout.contains("w-010"), "{}", run.output());
    assert!(
        run.stdout.contains("review_binding_through"),
        "отказ не назвал границу: {}",
        run.output()
    );

    // Профиль без права loosen не приземляет ослабление: граница не в силе.
    let run = land_boundary(&repo, "a-plain");
    assert_refused(&run, "loosen-denied");
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
}

/// Приземление после границы с висячим ревью отказывается, как сейчас: граница
/// в силе, но событие внесено позже её. Команда work land границу не читает.
#[test]
fn a_landing_after_the_boundary_is_not_forgiven() {
    let repo = repo("through-after");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    boundary_in_force(&repo, &journal);
    assert_passes(&range_gate(&repo, &base));

    stale_landing(&repo, "w-011", "a-anna", &[RESOLVED]);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(run.stdout.contains("w-011"), "{}", run.output());
    assert!(
        !run.stdout.contains("work w-010 has radius"),
        "приземление до границы названо отказом: {}",
        run.output()
    );

    // Команда: висячий снимок отказан, граница ему не помогает.
    start(&repo, "w-012", "a-opus");
    repo.write("notes-w-012.txt", "содержание\n");
    let dangling = dangling_snapshot(&repo);
    add_review_naming(
        &repo,
        "v-w-012",
        "w-012",
        "a-sonnet",
        &[RESOLVED],
        &dangling,
    );
    repo.commit_work("[FEAT](cli): значение", "w-012");
    let run = land_as(&repo, "w-012", "a-anna");
    assert_refused(&run, "review-not-durable");

    // Хук: приземление, дописанное в рабочий журнал, новее границы и не прощается.
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &events("w-012", "a-anna", &commit, &tree, None));
    assert_rechecked(&gate(&repo), "review-not-durable");
}

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";

/// Лёгкий репозиторий для хука сообщения: два коммита, чтобы граница могла
/// называть более ранний и более поздний.
fn light(name: &str) -> (TempRepo, String, String) {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    let message = [
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): основа",
        "-m",
        "Dacc-Work: w-dec",
    ];
    repo.git(&message);
    let older = head(&repo);
    repo.write("notes.txt", "правка\n");
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): правка",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    let newer = head(&repo);
    (repo, older, newer)
}

/// `dacc.toml` лёгкого репозитория: пол 47 и граница.
fn keyed(boundary: &str) -> String {
    format!("doctest_floor = \"47\"\nreview_binding_through = \"{boundary}\"\n")
}

/// Коммит `dacc.toml` с текстом `text` командой commit (хук по индексу).
fn tool_commit(repo: &TempRepo, text: &str, trailer: &str) -> Run {
    repo.write("dacc.toml", text);
    let file = repo.outside(
        "through-message.txt",
        &format!("[CHORE](cli): граница\n\nDacc-Work: w-dec\n{trailer}"),
    );
    repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "dacc.toml",
    ])
}

/// Коммит, вводящий ключ без трейлера `Dacc-Loosen`, отвергается: введение
/// границы — ослабление; с причиной проходит.
#[test]
fn introducing_the_key_needs_the_loosen_trailer() {
    let (repo, older, _) = light("through-unsigned");
    let run = tool_commit(&repo, &keyed(&older), "");
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains("review_binding_through moved"), "{out}");
    let run = tool_commit(
        &repo,
        &keyed(&older),
        "Dacc-Loosen: граница принята владельцем\n",
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Перенос границы назад — ужесточение: проходит без трейлера. Снятие границы —
/// тоже. Перенос вперёд снова — ослабление.
#[test]
fn moving_the_boundary_back_or_dropping_it_is_free() {
    let (repo, older, newer) = light("through-backward");
    let run = tool_commit(
        &repo,
        &keyed(&newer),
        "Dacc-Loosen: граница принята владельцем\n",
    );
    assert_eq!(run.code, 0, "{}", run.output());
    let run = tool_commit(&repo, &keyed(&older), "");
    assert_eq!(run.code, 0, "{}", run.output());
    let run = tool_commit(&repo, "doctest_floor = \"47\"\n", "");
    assert_eq!(run.code, 0, "{}", run.output());
    let run = tool_commit(&repo, &keyed(&newer), "");
    assert_eq!(run.code, 4, "{}", run.output());
    assert!(
        run.output().contains("review_binding_through moved"),
        "{}",
        run.output()
    );
}

/// Граница не снимает остальные проверки приземления: приземление до границы без
/// права приземления отказывает так же.
#[test]
fn the_boundary_keeps_the_landing_right() {
    let repo = repo("through-landing-right");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-nolanding", &[RESOLVED]);
    boundary_in_force(&repo, &journal);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "landing-denied");
    assert!(run.stdout.contains("a-nolanding"), "{}", run.output());
}

/// Открытая находка ревью приземления до границы по-прежнему отказывает: граница
/// прощает привязку к дереву, не содержание ревью.
#[test]
fn the_boundary_keeps_the_open_findings() {
    let repo = repo("through-open-findings");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[OPEN]);
    boundary_in_force(&repo, &journal);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-open-findings");
    assert!(run.stdout.contains("w-010"), "{}", run.output());
}

/// Независимость ревьюера остаётся: ревью того же агента, что автор, не
/// засчитывается и под границей.
#[test]
fn the_boundary_keeps_the_independence_of_the_reviewer() {
    let repo = repo("through-independence");
    let base = head(&repo);
    start(&repo, "w-010", "a-opus");
    repo.write("notes-w-010.txt", "содержание\n");
    let dangling = dangling_snapshot(&repo);
    add_review_naming(&repo, "v-w-010", "w-010", "a-opus2", &[RESOLVED], &dangling);
    repo.commit_work("[FEAT](cli): значение", "w-010");
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    forge(&repo, &events("w-010", "a-anna", &commit, &tree, None));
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
    let journal = head(&repo);
    boundary_in_force(&repo, &journal);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-independent");
}

/// Граница обязана называть коммит истории, который был до её объявления: коммит
/// позже объявления прощал бы новые приземления, и такая граница не в силе, даже
/// приземлённая.
#[test]
fn a_boundary_after_its_own_commit_is_not_in_force() {
    let repo = repo("through-future");
    let base = head(&repo);
    stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    repo.write("notes-future.txt", "позже\n");
    let future = dangling_snapshot(&repo);
    boundary_in_force(&repo, &future);
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(
        run.stdout.contains("review_binding_through"),
        "{}",
        run.output()
    );
}

/// Ключ с отступом — тоже ключ (разбор настройки обрезает строку): ослабляющий
/// коммит находится по сравнению настроек, а не по тексту строки. Не приземлённый
/// он границы не даёт; приземлённый даёт.
#[test]
fn an_indented_key_is_judged_like_any_other() {
    let repo = repo("through-indented");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    let text = format!("doctest_floor = \"0\"\n  review_binding_through = \"{journal}\"\n");
    commit_toml(&repo, &text, "w-002");
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(
        run.stdout
            .contains("not landed by a profile holding the loosen right"),
        "{}",
        run.output()
    );

    work_support::assert_ok(&land_boundary(&repo, "a-loosener"));
    assert_passes(&range_gate(&repo, &base));
}

/// Слияние, которое само вносит ключ (разрешение конфликта), — тоже ослабляющий
/// коммит: хук слияний не судит, и граница, не приземлённая никем, не в силе.
#[test]
fn a_merge_that_introduces_the_key_is_judged() {
    let repo = repo("through-merge-evil");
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
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    assert!(
        run.stdout
            .contains("not landed by a profile holding the loosen right"),
        "{}",
        run.output()
    );
}

/// Слияние, принёсшее приземлённый ключ со стороны, ключ не вносит: он унаследован,
/// и судится коммит, который его ввёл. Граница остаётся в силе.
#[test]
fn a_merge_that_inherits_a_landed_key_keeps_it_in_force() {
    let repo = repo("through-merge-inherits");
    let base = head(&repo);
    let journal = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    let main = repo
        .git(&["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned();
    repo.git(&["checkout", "-q", "-b", "side"]);
    boundary_in_force(&repo, &journal);
    repo.git(&["checkout", "-q", &main]);
    repo.write("other.txt", "заметка\n");
    repo.commit_work("[DOCS](cli): заметка", "w-001");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_passes(&range_gate(&repo, &base));
}

/// Второй перенос границы вперёд судится по своему значению: каждый ослабляющий
/// коммит называет коммит до себя, а не нынешнюю границу. Пока второй перенос не
/// приземлён, граница не в силе; приземлённые оба — в силе.
#[test]
fn a_second_forward_move_is_judged_by_its_own_value() {
    let repo = repo("through-two-moves");
    let base = head(&repo);
    let first = stale_landing(&repo, "w-010", "a-anna", &[RESOLVED]);
    declare(&repo, &first);
    work_support::assert_ok(&land_boundary(&repo, "a-loosener"));
    let second = stale_landing(&repo, "w-011", "a-anna", &[RESOLVED]);
    let moved = commit_toml(&repo, &through_text(&second), "w-020");
    let run = range_gate(&repo, &base);
    assert_rechecked(&run, "review-not-durable");
    let named = format!("commit {}, which introduced", &moved[..12]);
    assert!(run.stdout.contains(&named), "{}", run.output());

    work_support::assert_ok(&land_work(&repo, "w-020", "a-loosener"));
    assert_passes(&range_gate(&repo, &base));
}
