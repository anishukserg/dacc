//! Граница истории в перечне doc/names-boundary.txt (работа
//! w-names-history-boundary): pre-push судит внешние имена только в коммитах
//! после границы, а строки перечня, не пути, судятся на имена. Имя в сценариях
//! синтетическое.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 6 мест на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use crate::common;
use crate::push_support;

use common::{Run, TempRepo};
use std::fs;

const ZERO: &str = "0000000000000000000000000000000000000000";
const LEAK: &str = "след ZZVneshniy внутри\n";

fn with_external_names(repo: &TempRepo) {
    fs::write(repo.path(".git/info/dacc-external-names"), "zzvneshniy\n").expect("список записан");
}

fn gate_hits(run: &Run) -> Vec<&str> {
    run.stdout
        .lines()
        .filter_map(|line| line.strip_prefix("  external name in file: "))
        .collect()
}

/// Проверка до push вершины `local` при удалённой вершине `remote`.
fn push(repo: &TempRepo, local: &str, remote: &str) -> Run {
    push_support::check(repo, local, remote)
}

fn commit(repo: &TempRepo, message: &str) -> String {
    push_support::commit(repo, message)
}

fn files_in(run: &Run) -> Vec<&str> {
    run.stderr
        .lines()
        .filter_map(|line| line.strip_prefix("  file: "))
        .collect()
}

/// История: первый коммит с именем, второй его убирает (граница), третий
/// кладёт перечень с директивой границы. Возвращает (имя, граница, перечень).
fn history_with_boundary(repo: &TempRepo) -> (String, String, String) {
    with_external_names(repo);
    repo.write("old.txt", LEAK);
    let old = commit(repo, "с именем");
    fs::remove_file(repo.path("old.txt")).expect("файл убран");
    repo.write("clean.txt", "чисто\n");
    let boundary = commit(repo, "граница");
    let list = format!("# граница истории\n@history-boundary {boundary}\n");
    repo.write("doc/names-boundary.txt", &list);
    let listed = commit(repo, "перечень");
    (old, boundary, listed)
}

fn counted(run: &Run, count: usize, boundary: &str) -> bool {
    let tail = format!(
        "{count} commit(s) after the history boundary {}",
        &boundary[..12]
    );
    run.stderr.contains(&tail)
}

#[test]
fn push_does_not_judge_the_ancestors_of_the_history_boundary() {
    let repo = TempRepo::new("names-history-ancestor");
    let (old, boundary, listed) = history_with_boundary(&repo);
    let run = push(&repo, &listed, ZERO);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(counted(&run, 1, &boundary), "{}", run.output());
    assert!(!run.stderr.contains("external name in"), "{}", run.output());
    // Без директивы тот же push судит и коммит с именем.
    repo.write("doc/names-boundary.txt", "# граница истории\n");
    let plain = commit(&repo, "перечень без границы");
    let run = push(&repo, &plain, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(files_in(&run), ["old.txt"], "{}", run.output());
    let short = repo.git(&["rev-parse", "--short", &old]);
    assert!(run.stderr.contains(short.trim()), "{}", run.output());
    assert!(!run.stderr.contains("history boundary"), "{}", run.output());
}

#[test]
fn push_refuses_a_name_in_a_commit_after_the_history_boundary() {
    let repo = TempRepo::new("names-history-after");
    let (old, boundary, _) = history_with_boundary(&repo);
    repo.write("new.txt", LEAK);
    let leak = commit(&repo, "подложено");
    let run = push(&repo, &leak, ZERO);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(counted(&run, 2, &boundary), "{}", run.output());
    assert_eq!(files_in(&run), ["new.txt"], "{}", run.output());
    let short = repo.git(&["rev-parse", "--short", &old]);
    assert!(!run.stderr.contains(short.trim()), "{}", run.output());
}

#[test]
fn push_refuses_a_history_boundary_it_cannot_use() {
    let repo = TempRepo::new("names-history-missing");
    let (_, boundary, listed) = history_with_boundary(&repo);
    let boundary_list = |text: &str| {
        repo.write("doc/names-boundary.txt", text);
        let tip = commit(&repo, "перечень");
        push(&repo, &tip, ZERO)
    };
    let unknown = "2222222222222222222222222222222222222222";
    let cases = [
        (format!("@history-boundary {unknown}\n"), "is not a commit"),
        (
            format!("@history-boundary {}\n", &boundary[..7]),
            "full lowercase",
        ),
        (
            format!("@history-boundary {}\n", boundary.to_uppercase()),
            "full lowercase",
        ),
        ("@history-boundary\n".to_owned(), "full lowercase"),
        (
            format!("@history-boundary {boundary}\n@history-boundary {listed}\n"),
            "one is allowed",
        ),
    ];
    for (text, reason) in cases {
        let run = boundary_list(&text);
        assert_eq!(run.code, 1, "{text}: {}", run.output());
        assert!(run.stderr.contains(reason), "{text}: {}", run.output());
        assert!(
            run.stdout.contains("PUSH-CHECK REFUSED"),
            "{}",
            run.output()
        );
    }
    // Коммит есть, но вне истории вершины: отказ, а не пропуск.
    repo.git(&["checkout", "-q", "-b", "side", &boundary]);
    repo.write("side.txt", "чисто\n");
    let side = commit(&repo, "боковой");
    repo.git(&["checkout", "-q", "master"]);
    let run = boundary_list(&format!("@history-boundary {side}\n"));
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("is not in the history"),
        "{}",
        run.output()
    );
}

#[test]
fn a_comment_and_a_directive_of_the_listing_are_judged_for_names() {
    let repo = TempRepo::new("names-history-judged");
    with_external_names(&repo);
    repo.write("leak.txt", LEAK);
    // Директива не путь исключения: строка с `leak.txt` его не освобождает.
    repo.write("doc/names-boundary.txt", "@history-boundary leak.txt\n");
    let run = repo.tool(&["gate"]);
    assert_eq!(gate_hits(&run), ["leak.txt"], "{}", run.output());
    repo.write("leak.txt", "чисто\n");
    repo.write("doc/names-boundary.txt", "# граница\n");
    let id = commit(&repo, "основа");
    for line in [
        format!("# граница ZZVneshniy\n@history-boundary {id}\n"),
        "@note ZZVneshniy\n".to_owned(),
    ] {
        repo.write("doc/names-boundary.txt", &line);
        let run = repo.tool(&["gate"]);
        assert_eq!(
            gate_hits(&run),
            ["doc/names-boundary.txt"],
            "{line}: {}",
            run.output()
        );
        let tip = commit(&repo, "имя в перечне");
        let run = push(&repo, &tip, ZERO);
        assert_eq!(run.code, 1, "{line}: {}", run.output());
        assert_eq!(
            files_in(&run),
            ["doc/names-boundary.txt"],
            "{line}: {}",
            run.output()
        );
        repo.git(&["reset", "-q", "--hard", &id]);
    }
    // Имя в строке директивы судится и шагом калитки.
    repo.write(
        "doc/names-boundary.txt",
        &format!("@history-boundary {id} ZZVneshniy\n"),
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(
        gate_hits(&run),
        ["doc/names-boundary.txt"],
        "{}",
        run.output()
    );
}

#[test]
fn the_history_boundary_meets_a_known_remote_tip() {
    let repo = TempRepo::new("names-history-remote");
    let (old, boundary, listed) = history_with_boundary(&repo);
    repo.write("a.txt", "чисто\n");
    let first = commit(&repo, "первый");
    repo.write("b.txt", "чисто\n");
    let tip = commit(&repo, "второй");
    // Удалённая вершина старше границы: судится пересечение — граница и её
    // предки (в том числе коммит с именем) отброшены, три коммита после неё.
    let run = push(&repo, &tip, &old);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(counted(&run, 3, &boundary), "{}", run.output());
    // Удалённая вершина новее границы: судятся коммиты только после неё.
    let run = push(&repo, &tip, &listed);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(counted(&run, 2, &boundary), "{}", run.output());
    let run = push(&repo, &tip, &first);
    assert!(counted(&run, 1, &boundary), "{}", run.output());
}
