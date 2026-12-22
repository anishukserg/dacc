use super::super::baseline::keys;
use super::super::baseline_test_tree::TestTree;
use super::*;

/// Кластер вида `FUNCTION` уровня `severity` из членов `(файл, строка)`.
fn cluster(severity: &str, name: &str, members: &[(&str, usize)]) -> String {
    kind_cluster("FUNCTION", severity, name, members)
}

/// Кластер вида `kind` уровня `severity` из членов `(файл, строка)`.
fn kind_cluster(kind: &str, severity: &str, name: &str, members: &[(&str, usize)]) -> String {
    let members: Vec<String> = members
        .iter()
        .map(|(file, line)| format!(r#"{{"file": "{file}", "line": {line}}}"#))
        .collect();
    format!(
        r#"{{"kind": "{kind}", "name": "{name}", "severity": "{severity}", "min_sim": 0.9, "members": [{}]}}"#,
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

/// Дерево, где в каждом из файлов `names` на строке 1 определена функция с именем файла
/// (`a.rs` — `fn a()`), так что отчёт по `(файл, 1)` читается.
fn fixture(test: &str, names: &[&str]) -> TestTree {
    let tree = TestTree::new(test);
    for name in names {
        let stem = name.trim_end_matches(".rs");
        tree.write(name, &format!("fn {stem}() {{}}\n"));
    }
    tree
}

fn found_in(tree: &TestTree, clusters: &[String]) -> Vec<Line> {
    dup_defs_lines(&report(clusters), "", &tree.dir).expect("отчёт принят")
}

fn rejection(tree: &TestTree, stdout: &str, stderr: &str) -> String {
    dup_defs_lines(stdout, stderr, &tree.dir).expect_err("отчёт не принят")
}

#[test]
fn a_member_of_an_error_cluster_is_a_line_keyed_by_kind_own_name_and_file() {
    let tree = fixture("dd-key", &["a.rs", "b.rs"]);
    let found = found_in(
        &tree,
        &[cluster("ERROR", "a/b", &[("a.rs", 1), ("./b.rs", 1)])],
    );
    assert_eq!(keys(&found), ["FUNCTION|a|a.rs", "FUNCTION|b|b.rs"]);
    assert_eq!(found[0].1, "a/b: also in b.rs");
    assert_eq!(found[1].1, "a/b: also in a.rs");
}

/// Состав кластера cross-name меняется (новый член, ушедший член) — ключи прочих членов прежние;
/// переименование члена меняет ключ только его файла.
#[test]
fn a_changed_composition_of_a_cross_name_cluster_keeps_the_keys_of_the_other_members() {
    let tree = fixture("dd-composition", &["a.rs", "b.rs", "c.rs"]);
    let pair = found_in(
        &tree,
        &[cluster("ERROR", "a/b", &[("a.rs", 1), ("b.rs", 1)])],
    );
    let triple = found_in(
        &tree,
        &[cluster(
            "ERROR",
            "a/b/c",
            &[("a.rs", 1), ("b.rs", 1), ("c.rs", 1)],
        )],
    );
    let fewer = found_in(
        &tree,
        &[cluster("ERROR", "a/c", &[("a.rs", 1), ("c.rs", 1)])],
    );
    let kept = ["FUNCTION|a|a.rs", "FUNCTION|b|b.rs"];
    assert_eq!(keys(&pair), kept);
    assert_eq!(keys(&triple), [kept[0], kept[1], "FUNCTION|c|c.rs"]);
    assert_eq!(keys(&fewer), [kept[0], "FUNCTION|c|c.rs"]);

    tree.write("b.rs", "fn renamed() {}\n");
    let renamed = found_in(
        &tree,
        &[cluster("ERROR", "a/renamed", &[("a.rs", 1), ("b.rs", 1)])],
    );
    assert_eq!(keys(&renamed), [kept[0], "FUNCTION|renamed|b.rs"]);
}

#[test]
fn warning_and_info_clusters_give_no_line_but_are_still_checked() {
    let tree = fixture("dd-levels", &["a.rs", "b.rs"]);
    let clusters = [
        cluster("WARNING", "w", &[("a.rs", 1), ("b.rs", 1)]),
        cluster("INFO", "i", &[("a.rs", 1), ("b.rs", 1)]),
    ];
    assert!(found_in(&tree, &clusters).is_empty());
    let odd = report(&[cluster("NOTE", "n", &[("a.rs", 1)])]);
    assert_eq!(
        rejection(&tree, &odd, ""),
        "find-dup-defs output: unknown severity `NOTE`"
    );
    // Форма члена судится и у кластера, который в базу не идёт.
    for level in ["WARNING", "INFO"] {
        let no_line = format!(
            r#"{{"groups": [{{"kind": "FUNCTION", "name": "f", "severity": "{level}", "members": [{{"file": "a.rs"}}]}}], "summary": {{"total": 1}}}}"#
        );
        assert!(
            rejection(&tree, &no_line, "").contains("no count `line`"),
            "{level}"
        );
    }
}

#[test]
fn same_name_members_of_a_file_are_numbered_by_line_across_clusters() {
    let tree = TestTree::new("dd-numbers");
    tree.write("a.rs", &"fn f() {}\n".repeat(30));
    tree.write("b.rs", "fn f() {}\n");
    let clusters = [
        cluster("ERROR", "f", &[("a.rs", 30), ("a.rs", 10)]),
        cluster("ERROR", "f", &[("a.rs", 20), ("b.rs", 1)]),
    ];
    let found = found_in(&tree, &clusters);
    assert_eq!(
        keys(&found),
        [
            "FUNCTION|f|a.rs",
            "FUNCTION|f|a.rs|#2",
            "FUNCTION|f|a.rs|#3",
            "FUNCTION|f|b.rs"
        ]
    );
    assert_eq!(found[0].1, "f: same file only");
    assert_eq!(found[1].1, "f: also in b.rs");
}

#[test]
fn the_same_place_in_two_clusters_is_one_member() {
    let tree = fixture("dd-place", &["a.rs", "b.rs", "c.rs"]);
    let clusters = [
        cluster("ERROR", "a/b", &[("a.rs", 1), ("b.rs", 1)]),
        cluster("ERROR", "a/c", &[("a.rs", 1), ("c.rs", 1)]),
    ];
    let found = found_in(&tree, &clusters);
    assert_eq!(
        keys(&found),
        ["FUNCTION|a|a.rs", "FUNCTION|b|b.rs", "FUNCTION|c|c.rs"]
    );
    // Описание берётся у первого кластера, где место встретилось (порядок отчёта), а не у последнего.
    assert_eq!(found[0].1, "a/b: also in b.rs");
}

#[test]
fn keys_do_not_depend_on_line_numbers() {
    let tree = TestTree::new("dd-lines");
    tree.write("a.rs", "fn a() {}\n\n\n\nfn a2() {}\n");
    tree.write("b.rs", "\n\nfn b() {}\n");
    let before = found_in(&tree, &[cluster("ERROR", "x", &[("a.rs", 1), ("b.rs", 3)])]);
    tree.write("a.rs", "// c\nfn a() {}\n");
    tree.write("b.rs", "fn b() {}\n");
    let after = found_in(&tree, &[cluster("ERROR", "x", &[("a.rs", 2), ("b.rs", 1)])]);
    assert_eq!(keys(&before), keys(&after));
}

#[test]
fn a_long_description_names_the_first_files_and_counts_the_rest() {
    let names: Vec<String> = (0..7).map(|n| format!("f{n}.rs")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let tree = fixture("dd-long", &refs);
    let members: Vec<(&str, usize)> = refs.iter().map(|name| (*name, 1)).collect();
    let found = found_in(&tree, &[cluster("ERROR", "f", &members)]);
    assert_eq!(
        found[0].1,
        "f: also in f1.rs, f2.rs, f3.rs, f4.rs, and 2 more"
    );
}

/// Определения: видимость и модификаторы не мешают прочитать имя.
#[test]
fn the_name_is_read_after_visibility_and_modifiers() {
    for (line, name) in [
        ("fn plain() {", "plain"),
        ("    pub(crate) fn nested() {", "nested"),
        ("pub(in crate::a) const fn constant() -> u8 {", "constant"),
        ("pub async fn later() {", "later"),
        ("pub unsafe extern \"C\" fn foreign() {", "foreign"),
        ("const LIMIT: usize = 3;", "LIMIT"),
        ("pub static mut COUNT: u8 = 0;", "COUNT"),
        ("pub(super) struct Form {", "Form"),
        ("enum Kind {", "Kind"),
        ("type Alias = u8;", "Alias"),
        ("pub const unsafe fn raw() {", "raw"),
        ("const extern \"C\" fn abi() {", "abi"),
        ("default fn special() {", "special"),
        ("pub trait Shape {", "Shape"),
        ("union Bits {", "Bits"),
        ("const fn_x: u8 = 1;", "fn_x"),
        ("pub fn r#type() {", "r#type"),
        ("const r#match: u8 = 1;", "r#match"),
        ("fn r_hash() {", "r_hash"),
    ] {
        assert_eq!(member_name(line, 1), Some(name), "{line}");
    }
    for line in [
        "",
        "    let x = 1;",
        "#[test]",
        "fn",
        "fn (x)",
        "pub struct",
        "fn r#",
        "fn r#(x)",
        "const fn",
    ] {
        assert_eq!(member_name(line, 1), None, "{line:?}");
    }
    assert_eq!(member_name("fn a() {}\n", 2), None);
    assert_eq!(member_name("fn a() {}\n", 0), None);
}

/// Форма, которую rustfmt разносит по строкам, — отказ с местом, а не чужое имя; однострочная
/// обёртка читается по имени обёртки.
#[test]
fn a_line_that_holds_more_than_the_definition_is_refused_or_read_by_its_wrapper() {
    assert_eq!(member_name("#[inline] pub fn a() {}", 1), None);
    assert_eq!(member_name("pub", 1), None);
    assert_eq!(
        member_name("mod inner { pub fn alpha() {} }", 1),
        Some("inner")
    );
    assert_eq!(member_name("trait T { fn m(&self) {} }", 1), Some("T"));
}

/// Два члена одного имени и файла разных видов — разные ключи, без `|#2`.
#[test]
fn members_of_one_name_and_file_of_different_kinds_get_different_keys() {
    let tree = TestTree::new("dd-kinds");
    tree.write("a.rs", "const a: u8 = 1;\nfn a() {}\n");
    tree.write("b.rs", "const b: u8 = 1;\nfn b() {}\n");
    let clusters = [
        kind_cluster("CONSTANT", "ERROR", "a/b", &[("a.rs", 1), ("b.rs", 1)]),
        cluster("ERROR", "a/b", &[("a.rs", 2), ("b.rs", 2)]),
    ];
    assert_eq!(
        keys(&found_in(&tree, &clusters)),
        [
            "CONSTANT|a|a.rs",
            "CONSTANT|b|b.rs",
            "FUNCTION|a|a.rs",
            "FUNCTION|b|b.rs"
        ]
    );
}

/// Строка определения, которая не читается, — отказ с местом, а не имя кластера вместо неё.
#[test]
fn a_member_whose_definition_line_is_not_read_refuses_with_its_place() {
    let tree = fixture("dd-unread", &["a.rs"]);
    tree.write("b.rs", "let x = 1;\n");
    let group = report(&[cluster("ERROR", "a/b", &[("a.rs", 1), ("b.rs", 1)])]);
    assert_eq!(
        rejection(&tree, &group, ""),
        "find-dup-defs output: no definition name at b.rs:1"
    );
    let past = report(&[cluster("ERROR", "a", &[("a.rs", 9), ("b.rs", 1)])]);
    assert!(rejection(&tree, &past, "").contains("no definition name at a.rs:9"));
    let missing = report(&[cluster("ERROR", "a", &[("a.rs", 1), ("gone.rs", 1)])]);
    assert!(rejection(&tree, &missing, "").contains("gone.rs:1 is not read"));
}

#[test]
fn a_report_that_cannot_be_trusted_is_refused() {
    let tree = fixture("dd-untrusted", &["a.rs", "b.rs"]);
    let one = cluster("ERROR", "a/b", &[("a.rs", 1), ("b.rs", 1)]);
    let shaped = |group: &str| format!(r#"{{"groups": [{group}], "summary": {{"total": 1}}}}"#);
    let cases = [
        ("not json".to_owned(), "invalid JSON"),
        (
            r#"{"summary": {"total": 1}}"#.to_owned(),
            "no array `groups`",
        ),
        (r#"{"groups": []}"#.to_owned(), "no object `summary`"),
        (
            r#"{"groups": [], "summary": {"ERROR": 0}}"#.to_owned(),
            "no object `summary`",
        ),
        (
            r#"{"groups": [], "summary": {"total": 0}}"#.to_owned(),
            "`summary.total` is 0",
        ),
        (
            report(std::slice::from_ref(&one)).replace("\"total\": 1", "\"total\": 2"),
            "`summary.total` is 2, the report has 1 groups",
        ),
        (format!("{} tail", report(&[one])), "trailing characters"),
        (
            shaped(r#"{"name": "f", "severity": "ERROR", "members": []}"#),
            "no string `kind`",
        ),
        (
            shaped(r#"{"kind": "FUNCTION", "severity": "ERROR", "members": []}"#),
            "no string `name`",
        ),
        (
            shaped(r#"{"kind": "FUNCTION", "name": "f", "members": []}"#),
            "no string `severity`",
        ),
        (
            shaped(r#"{"kind": "FUNCTION", "name": "f", "severity": "ERROR"}"#),
            "no array `members`",
        ),
        (
            shaped(
                r#"{"kind": "FUNCTION", "name": "f", "severity": "ERROR", "members": [{"line": 1}]}"#,
            ),
            "no string `file`",
        ),
        (
            shaped(
                r#"{"kind": "FUNCTION", "name": "f", "severity": "ERROR", "members": [{"file": "a.rs"}]}"#,
            ),
            "no count `line`",
        ),
    ];
    for (text, reason) in cases {
        let error = rejection(&tree, &text, "");
        assert!(error.contains(reason), "{text}: {error}");
    }
}

#[test]
fn any_line_of_stderr_refuses_but_blank_lines_do_not() {
    let tree = fixture("dd-stderr", &["a.rs", "b.rs"]);
    let text = report(&[cluster("ERROR", "a/b", &[("a.rs", 1), ("b.rs", 1)])]);
    assert_eq!(
        dup_defs_lines(&text, "\n  \n", &tree.dir).map(|found| found.len()),
        Ok(2)
    );
    let error = rejection(&tree, &text, "\n  Warning: could not read a.rs\n");
    assert_eq!(
        error,
        "find-dup-defs wrote to stderr, its duplicates are unknown: Warning: could not read a.rs"
    );
    assert!(rejection(&tree, &text, "error: odd").contains("error: odd"));
}
