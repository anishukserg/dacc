use super::*;
use std::path::PathBuf;

/// Каталог теста с файлами членов групп; вывод cargo-dupes строится по ним.
struct Tree {
    dir: PathBuf,
}

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("dacc-dupes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("каталог");
        Tree { dir }
    }

    /// Пишет файл и возвращает члена группы, занимающего его целиком.
    fn member(&self, file: &str, name: &str, text: &str) -> String {
        fs::write(self.dir.join(file), text).expect("файл");
        span(file, name, 1, text.lines().count())
    }

    fn lines(&self, stdout: &str) -> Result<Vec<Line>, String> {
        dupes_lines(stdout, "", &self.dir)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn span(file: &str, name: &str, start: usize, end: usize) -> String {
    format!(
        r#"{{"name": "{name}", "kind": "function", "file": "./{file}", "line_start": {start}, "line_end": {end}}}"#
    )
}

fn group(fingerprint: &str, members: &[String]) -> String {
    format!(
        r#"{{"fingerprint": "{fingerprint}", "similarity": 1.0, "members": [{}]}}"#,
        members.join(", ")
    )
}

/// Два документа: счётчики с верным числом групп и массив групп.
fn output(groups: &[String]) -> String {
    format!(
        "{{\n  \"total_code_units\": 9,\n  \"exact_duplicate_groups\": {}\n}}\n\n[{}]\n",
        groups.len(),
        groups.join(",\n")
    )
}

/// Функция с пятью непустыми строками тела.
fn five(name: &str) -> String {
    format!("fn {name}() {{\n    let a = 1;\n    let b = 2;\n    let c = 3;\n    let d = 4;\n    a + b + c + d\n}}\n")
}

fn key(fingerprint: &str, file: &str, name: &str) -> String {
    format!("{fingerprint}|{file}|{name}")
}

fn keys(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|(key, _)| key.as_str()).collect()
}

#[test]
fn two_and_three_documents_give_the_same_lines() {
    let tree = Tree::new("documents");
    let one = tree.member("a.rs", "f", &five("f"));
    let two = tree.member("b.rs", "g", &five("g"));
    let two_documents = output(&[group("fp1", &[one, two])]);
    let three_documents = format!("{two_documents}\n[]\n");
    let lines = tree.lines(&two_documents).expect("два документа");
    assert_eq!(
        keys(&lines),
        [key("fp1", "a.rs", "f"), key("fp1", "b.rs", "g")]
    );
    assert_eq!(lines[0].1, "group of 2: a.rs:1-7, b.rs:1-7");
    assert_eq!(tree.lines(&three_documents), Ok(lines));
}

#[test]
fn a_warning_line_in_stderr_refuses_with_that_line() {
    let tree = Tree::new("warning");
    let stdout = output(&[]);
    for (stderr, shown) in [
        (
            "note: fine\nWarning: Failed to parse fx/src/lib.rs: cannot parse\n",
            "Warning: Failed to parse fx/src/lib.rs: cannot parse",
        ),
        (
            "Warning: Failed to read ./src/latin.rs: stream did not contain valid UTF-8\n",
            "Warning: Failed to read ./src/latin.rs: stream did not contain valid UTF-8",
        ),
        ("  \tWarning: anything else\n", "Warning: anything else"),
    ] {
        let refused = dupes_lines(&stdout, stderr, &tree.dir).expect_err(stderr);
        assert!(
            refused.ends_with(&format!(": {shown}")),
            "{stderr}: {refused}"
        );
    }
    assert_eq!(
        dupes_lines(
            &stdout,
            "note: fine\nthe Warning: is not first\n",
            &tree.dir
        ),
        Ok(Vec::new())
    );
}

#[test]
fn a_malformed_output_is_refused() {
    let tree = Tree::new("malformed");
    let counts = r#"{"exact_duplicate_groups": 0}"#;
    for (stdout, expected) in [
        (String::new(), "unexpected end of input"),
        (counts.to_owned(), "fewer than two JSON documents"),
        ("[] []".to_owned(), "not an object with a count"),
        (
            r#"{"exact_duplicate_groups": "0"} []"#.to_owned(),
            "not an object with a count",
        ),
        (format!("{counts} {{}}"), "not an array of groups"),
        (
            format!("{counts} [] [] []"),
            "unexpected text after the groups",
        ),
        (
            format!("{counts} [] garbage"),
            "unexpected text after the groups",
        ),
        (
            format!("{counts} [] {{}}"),
            "unexpected text after the groups",
        ),
        (
            r#"{"exact_duplicate_groups": 1} []"#.to_owned(),
            "`exact_duplicate_groups` is 1",
        ),
        (format!("{counts} [{{}}]"), "`exact_duplicate_groups` is 0"),
        (
            r#"{"exact_duplicate_groups": 1} [{}]"#.to_owned(),
            "no string `fingerprint`",
        ),
    ] {
        let refused = tree.lines(&stdout).expect_err(&stdout);
        assert!(refused.contains(expected), "{stdout}: {refused}");
    }
}

#[test]
fn bodies_that_differ_only_in_whitespace_and_comments_are_a_subgroup() {
    let tree = Tree::new("whitespace");
    let plain = tree.member("a.rs", "f", &five("f"));
    let noisy = tree.member(
        "b.rs",
        "f",
        "/// doc\nfn f() {\n    // note\n    let a   =  1;\n    let b = 2; /* two */\n\n    let c =\n        3;\n    let d = 4;\n    a + b + c + d // sum\n}\n",
    );
    let lines = tree
        .lines(&output(&[group("fp", &[plain, noisy])]))
        .expect("разобрано");
    assert_eq!(
        keys(&lines),
        [key("fp", "a.rs", "f"), key("fp", "b.rs", "f")]
    );
}

#[test]
fn a_different_signature_with_one_body_is_a_subgroup() {
    let tree = Tree::new("signature");
    let first = tree.member("a.rs", "f", &five("f"));
    let second = tree.member(
        "b.rs",
        "g",
        &five("g").replace(
            "fn g()",
            "pub(crate) fn g<T: Copy>(x: T) -> T where T: Sized",
        ),
    );
    let lines = tree
        .lines(&output(&[group("fp", &[first, second])]))
        .expect("разобрано");
    assert_eq!(lines.len(), 2);
}

#[test]
fn different_bodies_under_one_fingerprint_are_not_a_subgroup() {
    let tree = Tree::new("bodies");
    let first = tree.member("a.rs", "f", &five("f"));
    let second = tree.member("b.rs", "g", &five("g").replace("let d = 4", "let d = 5"));
    let third = tree.member("c.rs", "h", &five("h"));
    let lines = tree
        .lines(&output(&[group("fp", &[first, second, third])]))
        .expect("разобрано");
    // Третий равен первому: подгруппа из двух, второй член строки не даёт.
    assert_eq!(
        keys(&lines),
        [key("fp", "a.rs", "f"), key("fp", "c.rs", "h")]
    );
    let alone = tree.member("d.rs", "i", &five("i").replace("let d = 4", "let d = 6"));
    let first = tree.member("a.rs", "f", &five("f"));
    assert_eq!(
        tree.lines(&output(&[group("fp", &[first, alone])])),
        Ok(Vec::new())
    );
}

#[test]
fn a_body_of_four_filled_lines_stays_out_and_five_goes_in() {
    let tree = Tree::new("border");
    // Четыре непустых строки; пустые строки и строки комментариев не считаются.
    let four = "fn f() {\n    // one\n    let a = 1;\n\n    let b = 2;\n    /* two */\n    let c = 3;\n\n    a + b + c\n}\n";
    let filled = four.replace("    let a = 1;", "    let a = 1;\n    let z = 0;");
    let (first, second) = (
        tree.member("a.rs", "f", four),
        tree.member("b.rs", "f", four),
    );
    assert_eq!(
        tree.lines(&output(&[group("fp", &[first, second])])),
        Ok(Vec::new())
    );
    let (first, second) = (
        tree.member("a.rs", "f", &filled),
        tree.member("b.rs", "f", &filled),
    );
    let lines = tree
        .lines(&output(&[group("fp", &[first, second])]))
        .expect("пять строк");
    assert_eq!(lines.len(), 2);
}

/// У замыкания за `}` блока стоит хвост (`;`, `)`): он не идёт в счёт, и граница 4/5 та же, что у функций.
#[test]
fn a_closure_tail_after_the_last_brace_is_not_counted() {
    let tree = Tree::new("closure-tail");
    let closure = |tail: &str, filled: usize| {
        let body = "    let x = 1;\n".repeat(filled);
        format!("call(|| {{\n{body}}}{tail}\n")
    };
    for tail in [";", ")", "?;", ") {"] {
        for (filled, subgroup) in [(4, false), (5, true)] {
            let text = closure(tail, filled);
            let members = [
                tree.member("a.rs", "closure at ./a.rs:1", &text),
                tree.member("b.rs", "closure at ./b.rs:1", &text),
            ];
            let lines = tree
                .lines(&output(&[group("fp", &members)]))
                .expect("разобрано");
            assert_eq!(
                lines.len(),
                if subgroup { 2 } else { 0 },
                "{tail:?} {filled}"
            );
        }
    }
}

#[test]
fn a_closure_name_loses_its_line_number_and_a_repeated_key_folds() {
    let tree = Tree::new("closure");
    let text = format!("{}{}", five("f"), five("f"));
    let one = span_in(&tree, "a.rs", "closure at ./a.rs:1", &text, 1, 7);
    let two = span_in(&tree, "a.rs", "closure at ./a.rs:8", &text, 8, 14);
    let other = tree.member("b.rs", "closure at ./b.rs:1", &five("f"));
    let lines = tree
        .lines(&output(&[group("fp", &[one, two, other])]))
        .expect("разобрано");
    assert_eq!(
        keys(&lines),
        [key("fp", "a.rs", "closure"), key("fp", "b.rs", "closure")]
    );
    assert_eq!(lines[0].1, "group of 3: a.rs:1-7, a.rs:8-14, b.rs:1-7");
}

fn span_in(tree: &Tree, file: &str, name: &str, text: &str, start: usize, end: usize) -> String {
    fs::write(tree.dir.join(file), text).expect("файл");
    span(file, name, start, end)
}

#[test]
fn lines_are_sorted_by_key_and_described_by_group() {
    let tree = Tree::new("sorted");
    let in_z = tree.member("z.rs", "f", &five("f"));
    let in_y = tree.member("y.rs", "g", &five("g"));
    let in_x = tree.member("x.rs", "h", &five("h").replace("let a = 1", "let a = 9"));
    let in_w = tree.member("w.rs", "i", &five("i").replace("let a = 1", "let a = 9"));
    let lines = tree
        .lines(&output(&[
            group("bb", &[in_z, in_y]),
            group("aa", &[in_x, in_w]),
        ]))
        .expect("разобрано");
    assert_eq!(
        keys(&lines),
        [
            key("aa", "w.rs", "i"),
            key("aa", "x.rs", "h"),
            key("bb", "y.rs", "g"),
            key("bb", "z.rs", "f")
        ]
    );
}

#[test]
fn a_member_that_cannot_be_read_is_refused() {
    let tree = Tree::new("unreadable");
    let present = tree.member("a.rs", "f", &five("f"));
    let missing = span("gone.rs", "g", 1, 7);
    let refused = tree
        .lines(&output(&[group("fp", &[present.clone(), missing])]))
        .expect_err("нет файла");
    assert!(refused.contains("gone.rs"), "{refused}");
    for outside in [
        span("a.rs", "g", 1, 99),
        span("a.rs", "g", 0, 3),
        span("a.rs", "g", 5, 2),
    ] {
        let refused = tree
            .lines(&output(&[group("fp", &[present.clone(), outside.clone()])]))
            .expect_err(&outside);
        assert!(refused.contains("outside a.rs"), "{outside}: {refused}");
    }
}
