use super::super::baseline::keys;
use super::*;

/// Кластер вида `FUNCTION` уровня `severity` из членов `(файл, строка)`.
fn cluster(severity: &str, name: &str, members: &[(&str, usize)]) -> String {
    let members: Vec<String> = members
        .iter()
        .map(|(file, line)| format!(r#"{{"file": "{file}", "line": {line}}}"#))
        .collect();
    format!(
        r#"{{"kind": "FUNCTION", "name": "{name}", "severity": "{severity}", "min_sim": 0.9, "members": [{}]}}"#,
        members.join(", ")
    )
}

/// Документ отчёта с верным `summary.total`.
fn report(clusters: &[String]) -> String {
    format!(
        "{{\"groups\": [{}], \"summary\": {{\"total\": {}}}}}",
        clusters.join(", "),
        clusters.len()
    )
}

fn found_in(clusters: &[String]) -> Vec<Line> {
    dup_defs_lines(&report(clusters), "").expect("отчёт принят")
}

fn rejection(stdout: &str, stderr: &str) -> String {
    dup_defs_lines(stdout, stderr).expect_err("отчёт не принят")
}

#[test]
fn a_member_of_an_error_cluster_is_a_line_keyed_by_kind_name_and_file() {
    let found = found_in(&[cluster("ERROR", "f", &[("a.rs", 3), ("./b.rs", 9)])]);
    assert_eq!(keys(&found), ["FUNCTION|f|a.rs", "FUNCTION|f|b.rs"]);
    assert_eq!(found[0].1, "also in b.rs");
    assert_eq!(found[1].1, "also in a.rs");
}

#[test]
fn warning_and_info_clusters_give_no_line_but_are_still_checked() {
    let clusters = [
        cluster("WARNING", "w", &[("a.rs", 1), ("b.rs", 1)]),
        cluster("INFO", "i", &[("a.rs", 2), ("b.rs", 2)]),
    ];
    assert!(found_in(&clusters).is_empty());
    let odd = report(&[cluster("NOTE", "n", &[("a.rs", 1)])]);
    assert_eq!(
        rejection(&odd, ""),
        "find-dup-defs output: unknown severity `NOTE`"
    );
}

#[test]
fn same_name_members_of_a_file_are_numbered_by_line_across_clusters() {
    let clusters = [
        cluster("ERROR", "f", &[("a.rs", 30), ("a.rs", 10)]),
        cluster("ERROR", "f", &[("a.rs", 20), ("b.rs", 5)]),
    ];
    let found = found_in(&clusters);
    assert_eq!(
        keys(&found),
        [
            "FUNCTION|f|a.rs",
            "FUNCTION|f|a.rs|#2",
            "FUNCTION|f|a.rs|#3",
            "FUNCTION|f|b.rs"
        ]
    );
    assert_eq!(found[0].1, "same file only");
    assert_eq!(found[1].1, "also in b.rs");
}

#[test]
fn the_same_place_in_two_clusters_is_one_member() {
    let clusters = [
        cluster("ERROR", "f", &[("a.rs", 1), ("b.rs", 1)]),
        cluster("ERROR", "f", &[("a.rs", 1), ("c.rs", 1)]),
    ];
    let found = found_in(&clusters);
    assert_eq!(
        keys(&found),
        ["FUNCTION|f|a.rs", "FUNCTION|f|b.rs", "FUNCTION|f|c.rs"]
    );
}

#[test]
fn keys_do_not_depend_on_line_numbers() {
    let before = found_in(&[cluster("ERROR", "f", &[("a.rs", 3), ("b.rs", 9)])]);
    let after = found_in(&[cluster("ERROR", "f", &[("a.rs", 40), ("b.rs", 77)])]);
    assert_eq!(before, after);
}

#[test]
fn a_long_description_names_the_first_files_and_counts_the_rest() {
    let members: Vec<(String, usize)> = (0..7).map(|n| (format!("f{n}.rs"), 1)).collect();
    let refs: Vec<(&str, usize)> = members.iter().map(|(f, l)| (f.as_str(), *l)).collect();
    let found = found_in(&[cluster("ERROR", "f", &refs)]);
    assert_eq!(found[0].1, "also in f1.rs, f2.rs, f3.rs, f4.rs, and 2 more");
}

#[test]
fn a_report_that_cannot_be_trusted_is_refused() {
    let one = cluster("ERROR", "f", &[("a.rs", 1), ("b.rs", 1)]);
    let no_file = r#"{"groups": [{"kind": "FUNCTION", "name": "f", "severity": "ERROR", "members": [{"line": 1}]}], "summary": {"total": 1}}"#;
    let cases = [
        ("not json", "invalid JSON"),
        (r#"{"summary": {"total": 1}}"#, "no array `groups`"),
        (r#"{"groups": []}"#, "no object `summary`"),
        (
            r#"{"groups": [], "summary": {"ERROR": 0}}"#,
            "no object `summary`",
        ),
        (
            r#"{"groups": [], "summary": {"total": 0}}"#,
            "`summary.total` is 0",
        ),
        (
            &report(std::slice::from_ref(&one)).replace("\"total\": 1", "\"total\": 2"),
            "`summary.total` is 2, the report has 1 groups",
        ),
        (&format!("{} tail", report(&[one])), "trailing characters"),
        (no_file, "no string `file`"),
    ];
    for (text, reason) in cases {
        let error = rejection(text, "");
        assert!(error.contains(reason), "{text}: {error}");
    }
}

#[test]
fn any_line_of_stderr_refuses_but_blank_lines_do_not() {
    let text = report(&[cluster("ERROR", "f", &[("a.rs", 1), ("b.rs", 1)])]);
    assert_eq!(
        dup_defs_lines(&text, "\n  \n").map(|found| found.len()),
        Ok(2)
    );
    let error = rejection(&text, "\n  Warning: could not read a.rs\n");
    assert_eq!(
        error,
        "find-dup-defs wrote to stderr, its duplicates are unknown: Warning: could not read a.rs"
    );
    assert!(rejection(&text, "error: odd").contains("error: odd"));
}
