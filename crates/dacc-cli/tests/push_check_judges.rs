//! `push-check`, первый круг ревью (работа w-push-check): вердикт получает только
//! коммит, который сам прошёл все проверки, и первая строка общего вывода —
//! вердикт. Вердикт предку, которого не судили, подделать нельзя: коммит с
//! вердиктом не уносит из суда своих предков.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;
mod done_support;
mod forged_support;
mod independence_support;
mod push_support;
mod recheck_support;
mod work_support;

use common::TempRepo;
use forged_support::forged_landing;
use push_support::{commit, remote_at, seed_verdicts, ZERO};
use std::fs;

const VERSION: &str = push_support::TOOL_VERSION;

fn verdict_lines(repo: &TempRepo) -> Vec<String> {
    fs::read_to_string(repo.path(".git/dacc-push-verdicts"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Предок с внешним именем без своего вердикта, над ним коммит с вердиктом
/// (подставка: инструмент такого файла не пишет): вершина отказана, вердиктов
/// предкам не выдано.
#[test]
fn an_ancestor_with_an_external_name_is_judged_though_a_descendant_has_a_verdict() {
    let repo = TempRepo::new("judge-name");
    repo.write("clean.txt", "чисто\n");
    commit(&repo, "база");
    fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n").expect("список");
    repo.write("leak.txt", "след ZZVneshniy\n");
    commit(&repo, "след");
    fs::remove_file(repo.path("leak.txt")).expect("след убран из дерева");
    let top = commit(&repo, "чисто снова");
    seed_verdicts(&repo, VERSION, &[&top], &[]);
    let before = verdict_lines(&repo);
    remote_at(&repo, ZERO);

    let run = repo.tool(&["push-check", "origin", "--tip", &top]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("contains an external name"),
        "{}",
        run.output()
    );
    assert_eq!(verdict_lines(&repo), before, "вердикты записаны при отказе");
}

/// То же с приземлением, дописанным в журнал руками: коммит поверх него с
/// вердиктом не прячет его от перепроверки журнала.
#[test]
fn a_forged_landing_in_an_ancestor_is_rechecked_though_a_descendant_has_a_verdict() {
    let (repo, base, _) = forged_landing("judge-landing", "a-nolanding", None);
    repo.write("top.txt", "поверх\n");
    let top = commit(&repo, "поверх");
    seed_verdicts(&repo, VERSION, &[&top], &[]);
    let before = verdict_lines(&repo);

    let run = push_support::check_keeping(&repo, &top, &base);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains("[landing-denied]"), "{}", run.output());
    assert_eq!(verdict_lines(&repo), before, "вердикты записаны при отказе");
}

/// Общий вывод `2>&1`, как на терминале: первая строка — вердикт, заметки после.
fn merged(repo: &TempRepo, args: &[&str]) -> String {
    let mut words = vec!["-c", "exec \"$0\" \"$@\" 2>&1", common::BIN];
    words.extend_from_slice(args);
    let run = repo.system_program("sh", &words, "");
    run.stdout
}

#[test]
fn the_first_line_of_the_merged_output_is_the_verdict() {
    let repo = TempRepo::new("judge-first-line");
    repo.write("a.txt", "a\n");
    commit(&repo, "первый");
    remote_at(&repo, ZERO);
    // Списка имён нет: заметка об этом идёт после вердикта.
    let text = merged(&repo, &["push-check", "origin"]);
    let mut lines = text.lines();
    assert!(
        lines.next().unwrap_or("").starts_with("PUSH-CHECK OK"),
        "{text}"
    );
    assert!(text.contains("name list"), "{text}");

    repo.write("b.txt", "b\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[FEAT](cli): без основания"]);
    let text = merged(&repo, &["push-check", "origin"]);
    let first = text.lines().next().unwrap_or("");
    assert!(first.starts_with("PUSH-CHECK REFUSED"), "{text}");
    assert!(
        text.contains("name list") && text.contains("basis-trailer-missing"),
        "{text}"
    );
}
