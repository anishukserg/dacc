use super::super::baseline::keys;
use super::*;

/// Документ члена: `cycles` — готовый текст массива циклов.
fn document(member: &str, cycles: &str) -> String {
    let coupling = format!("{{\"cycles\": {cycles}, \"modules\": []}}");
    format!("{{\"member\":\"{member}\",\"report\":{{\n  \"summary\": {{}},\n  \"coupling\": {coupling}\n}}}}\n")
}

fn owned(members: &[&str]) -> Vec<String> {
    members.iter().map(|member| (*member).to_owned()).collect()
}

fn refused_with(stdout: &str, members: &[&str]) -> String {
    cycles_lines(stdout, "", &owned(members)).expect_err(stdout)
}

#[test]
fn a_good_output_gives_one_line_per_module_of_each_cycle() {
    let stdout = format!(
        "{}{}{}",
        document("b-crate", r#"[["y","x"],["q","p","r"]]"#),
        document("a-crate", "[]"),
        document("c-crate", r#"[["m","n"]]"#),
    );
    let lines = cycles_lines(&stdout, "", &owned(&["a-crate", "b-crate", "c-crate"]))
        .expect("годный вывод");
    assert_eq!(
        keys(&lines),
        [
            "b-crate::p",
            "b-crate::q",
            "b-crate::r",
            "b-crate::x",
            "b-crate::y",
            "c-crate::m",
            "c-crate::n",
        ]
    );
}

#[test]
fn the_description_is_the_sorted_cycle_cut_to_three_modules() {
    let stdout = document("m", r#"[["d","b","a","c","e"],["y","x"]]"#);
    let lines = cycles_lines(&stdout, "", &owned(&["m"])).expect("вывод");
    let describe = |key: &str| {
        lines
            .iter()
            .find(|(line, _)| line == key)
            .map(|(_, description)| description.as_str())
    };
    assert_eq!(describe("m::e"), Some("cycle of 5: a, b, c, and 2 more"));
    assert_eq!(describe("m::a"), describe("m::e"));
    assert_eq!(describe("m::x"), Some("cycle of 2: x, y"));
}

#[test]
fn a_member_without_cycles_and_a_cycle_free_workspace_give_no_lines() {
    let stdout = format!("{}{}", document("a", "[]"), document("b", "[]"));
    assert!(cycles_lines(&stdout, "", &owned(&["a", "b"]))
        .expect("без циклов")
        .is_empty());
}

#[test]
fn a_module_in_two_cycles_of_one_member_folds_into_the_first_line() {
    let stdout = document("m", r#"[["a","b"],["a","c"]]"#);
    let lines = cycles_lines(&stdout, "", &owned(&["m"])).expect("вывод");
    assert_eq!(keys(&lines), ["m::a", "m::b", "m::c"]);
    assert_eq!(lines[0].1, "cycle of 2: a, b");
}

#[test]
fn a_missing_member_an_extra_member_and_a_repeated_member_refuse() {
    let both = format!("{}{}", document("a", "[]"), document("b", "[]"));
    let missing = refused_with(&both, &["a", "b", "c"]);
    assert!(
        missing.contains("no document for the workspace members: c"),
        "{missing}"
    );
    let extra = refused_with(&both, &["a"]);
    assert!(
        extra.contains("outside the workspace snapshot: b"),
        "{extra}"
    );
    let repeated = format!("{both}{}", document("a", "[]"));
    let twice = refused_with(&repeated, &["a", "b"]);
    assert!(
        twice.contains("member `a` appears more than once"),
        "{twice}"
    );
}

#[test]
fn no_documents_refuse() {
    for stdout in ["", "\n  \n"] {
        let refused = refused_with(stdout, &["a"]);
        assert!(refused.contains("no documents"), "{refused}");
        let none = refused_with(stdout, &[]);
        assert!(none.contains("no documents"), "{none}");
    }
}

#[test]
fn a_report_without_coupling_or_with_wrong_cycles_refuses_by_member() {
    for report in [
        r#"{"summary": {}}"#,
        r#"{"coupling": null}"#,
        r#"{"coupling": {}}"#,
        r#"{"coupling": {"cycles": "none"}}"#,
        r#"{"coupling": {"cycles": ["ab"]}}"#,
        r#"{"coupling": {"cycles": [["a", 1]]}}"#,
        "[]",
    ] {
        let stdout = format!("{{\"member\":\"m\",\"report\":{report}}}");
        let refused = refused_with(&stdout, &["m"]);
        assert!(
            refused.starts_with("rustqual output for m: "),
            "{report}: {refused}"
        );
    }
    let disabled = refused_with(r#"{"member":"m","report":{"summary": {}}}"#, &["m"]);
    assert!(disabled.contains("no object `coupling`"), "{disabled}");
}

#[test]
fn a_document_without_a_member_or_a_report_refuses() {
    let no_member = refused_with(r#"{"report": {"coupling": {"cycles": []}}}"#, &["m"]);
    assert!(no_member.contains("no string `member`"), "{no_member}");
    let numeric = refused_with(r#"{"member": 1, "report": {}}"#, &["m"]);
    assert!(numeric.contains("no string `member`"), "{numeric}");
    let no_report = refused_with(r#"{"member": "m"}"#, &["m"]);
    assert!(no_report.contains("no object `report`"), "{no_report}");
}

#[test]
fn a_broken_or_empty_document_and_trailing_text_refuse() {
    for stdout in [
        r#"{"member":"m","report":}"#,
        "{\"member\":\"m\",\"report\":\n}\n",
        r#"{"member":"m","report":{"coupling":{"cycles":[]}"#,
        "No Rust source files found in crates/m",
    ] {
        let refused = refused_with(stdout, &["m"]);
        assert!(
            refused.contains("document 1 is not JSON"),
            "{stdout}: {refused}"
        );
    }
    let good = document("m", "[]");
    let trailing = refused_with(&format!("{good}rustqual: done\n"), &["m"]);
    assert!(trailing.contains("document 2 is not JSON"), "{trailing}");
    let second = refused_with(
        &format!("{good}{{\"member\":\"n\",\"report\":}}"),
        &["m", "n"],
    );
    assert!(second.contains("document 2 is not JSON"), "{second}");
}

#[test]
fn a_warning_line_of_the_stderr_refuses_even_with_a_good_output() {
    let stdout = document("m", "[]");
    for stderr in [
        "Warning: Failed to parse src/a.rs: unexpected token",
        "note: fine\n   Warning: could not read src/b.rs\n",
    ] {
        let refused = cycles_lines(&stdout, stderr, &owned(&["m"])).expect_err(stderr);
        assert!(
            refused.starts_with("rustqual did not read a file, its cycles are unknown: Warning:"),
            "{refused}"
        );
    }
    // Слово не в начале строки — не отказ.
    let lines = cycles_lines(&stdout, "note: Warning: x\nwarning: y\n", &owned(&["m"]));
    assert!(lines.expect("не в начале строки").is_empty());
}
