//! Охват правила и мера в байтах на крейтах-фикстурах (работа w-rule-scope, ADR-2026-068): члены,
//! область у мер без собственной области, правила с разными областями и пределами в одном
//! крейте, размер файла в байтах и двусторонний храповик долга на нём.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{check_crate, check_member, AllowEntry, MeasureBuf, Rule, Verdict};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

const ACTION: &str = "fix the violation or record known debt";

fn lines(limit: usize, test_limit: usize) -> MeasureBuf {
    MeasureBuf::parse(
        "file-lines",
        &format!("limit={limit},test_limit={test_limit}"),
    )
    .expect("a valid measure")
}

fn bytes(limit: usize) -> MeasureBuf {
    MeasureBuf::parse("file-bytes", &format!("limit={limit}")).expect("a valid measure")
}

fn allow(rule: &str, path: &str, measure: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure,
        discharge: "w-debt".to_owned(),
    }
}

/// Вердикт для члена `member`.
fn judge(f: &Fixture, member: Option<&str>, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
    check_member(
        member,
        &f.0,
        std::path::Path::new("src/lib.rs"),
        rules,
        allow,
    )
}

/// `n` функций по строке: ровно `n` production-строк.
fn body(n: usize) -> String {
    (0..n).map(|i| format!("pub fn f{i}() {{}}\n")).collect()
}

// --- члены ---

/// Правило для `core` судит `core` и не судит `io`; без имени члена правило с членами отказывает:
/// проверка не знает, кто она, и не молчит.
#[test]
fn a_rule_with_members_is_judged_only_in_the_named_member() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod big;\n")
        .file("src/big.rs", &body(5));
    let rules = [Rule::new("r-size", lines(3, 3)).with_members(&["core"])];

    assert_eq!(
        judge(&f, Some("core"), &rules, &[]).errors,
        [format!(
            "src/big.rs: r-size: 5 production lines, limit 3 — {ACTION}"
        )]
    );
    assert!(judge(&f, Some("io"), &rules, &[]).is_ok());
    assert_eq!(
        judge(&f, None, &rules, &[]).errors,
        [".: r-size: the rule is limited to members, and the name of this crate is unknown — call check_member with the member name"]
    );
    // `check_crate` — вызов без имени члена: правила без членов он судит как прежде.
    let plain = [Rule::new("r-size", lines(3, 3))];
    assert_eq!(
        check_crate(&f.0, std::path::Path::new("src/lib.rs"), &plain, &[]),
        judge(&f, Some("core"), &plain, &[])
    );
    assert_eq!(
        judge(&f, Some("io"), &plain, &[]).errors,
        judge(&f, None, &plain, &[]).errors
    );
}

/// Счёт файлов правила для калитки: нулевой у члена, где правило не действует, и в счёт входит
/// всякое правило с членами, даже без области.
#[test]
fn the_scanned_file_count_follows_the_members_of_the_rule() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod big;\n")
        .file("src/big.rs", &body(1));
    let rules = [
        Rule::new("r-members", lines(9, 9)).with_members(&["core"]),
        Rule::new("r-scope", lines(9, 9)).with_scope(&["src/big.rs"]),
        Rule::new("r-plain", lines(9, 9)),
    ];
    let core = judge(&f, Some("core"), &rules, &[]);
    assert_eq!(core.scope_files.get("r-members"), Some(&2));
    assert_eq!(core.scope_files.get("r-scope"), Some(&1));
    assert_eq!(core.scope_files.get("r-plain"), None);
    let io = judge(&f, Some("io"), &rules, &[]);
    assert_eq!(io.scope_files.get("r-members"), Some(&0));
    assert_eq!(io.scope_files.get("r-scope"), Some(&1));
}

/// Член, которому правило не принадлежит, не несёт и его долга: запись `dacc.allow` на файл
/// правила в чужом члене — запись на файл, которого правило не сканирует.
#[test]
fn an_allow_entry_for_a_rule_of_another_member_is_refused() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod big;\n")
        .file("src/big.rs", &body(5));
    let rules = [Rule::new("r-size", lines(3, 3)).with_members(&["core"])];
    let entry = [allow("r-size", "src/big.rs", 5)];
    assert!(judge(&f, Some("core"), &rules, &entry).is_ok());
    assert_eq!(
        judge(&f, Some("io"), &rules, &entry).errors,
        ["src/big.rs: r-size: allow entry names a file that is not among the scanned sources — remove the entry"]
    );
}

#[test]
fn a_required_attribute_and_a_pub_mod_count_are_limited_by_members_alone() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod a;\npub mod b;\npub mod c;\n")
        .file("src/a.rs", "")
        .file("src/b.rs", "")
        .file("src/c.rs", "");
    let attr = MeasureBuf::parse("required-attr", "attr=#![forbid(unsafe_code)]").expect("valid");
    let rules = [
        Rule::new("r-pub", MeasureBuf::PubModCount { max: 2 }).with_members(&["core"]),
        Rule::new("r-attr", attr).with_members(&["core"]),
    ];
    let core = judge(&f, Some("core"), &rules, &[]);
    assert_eq!(core.errors.len(), 2, "{:?}", core.errors);
    assert!(judge(&f, Some("io"), &rules, &[]).is_ok());
    // Область у мер корня не задаётся: корень один.
    let scoped = [Rule::new("r-pub", MeasureBuf::PubModCount { max: 2 }).with_scope(&["src/**"])];
    let errors = judge(&f, Some("core"), &scoped, &[]).errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with(".: r-pub: invalid reach (")
            && errors[0].contains("crate root")
            && errors[0].ends_with("— fix the members or the scope of the rule"),
        "{errors:?}"
    );
}

// --- область у мер без собственной области ---

/// Два правила `file-lines` с разными областями и пределами: общий предел 3 везде, кроме
/// `src/query/**`, где 6.
#[test]
fn two_file_lines_rules_with_different_scopes_and_limits_coexist() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod other;\n")
        .file("src/other.rs", &body(5))
        .file("src/query/plan.rs", &body(5))
        .file("src/query/exec.rs", &body(7));
    let rules = [
        Rule::new("r-size", lines(3, 3)).with_scope(&["**", "!src/query/**"]),
        Rule::new("r-size-query", lines(6, 6)).with_scope(&["src/query/**"]),
    ];
    let v = judge(&f, Some("core"), &rules, &[]);
    assert_eq!(
        v.errors,
        [
            format!("src/other.rs: r-size: 5 production lines, limit 3 — {ACTION}"),
            format!("src/query/exec.rs: r-size-query: 7 production lines, limit 6 — {ACTION}"),
        ]
    );
    assert_eq!(v.scope_files.get("r-size-query"), Some(&2));
}

/// Правила судят независимо: файл под двумя правилами обязан удовлетворять обоим, предел одного
/// не смягчает другое.
#[test]
fn a_file_under_two_rules_must_satisfy_both() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod query;\n")
        .file("src/query.rs", &body(5));
    let rules = [
        Rule::new("r-wide", lines(8, 8)).with_scope(&["src/**"]),
        Rule::new("r-tight", lines(3, 3)).with_scope(&["src/query.rs"]),
    ];
    assert_eq!(
        judge(&f, None, &rules, &[]).errors,
        [format!(
            "src/query.rs: r-tight: 5 production lines, limit 3 — {ACTION}"
        )]
    );
    f.file("src/query.rs", &body(9));
    assert_eq!(judge(&f, None, &rules, &[]).errors.len(), 2);
}

/// Долг лежит на паре «правило — файл»: файл вне области правила долга по нему не несёт.
#[test]
fn known_debt_is_per_rule_and_a_file_outside_the_scope_cannot_carry_it() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod other;\n")
        .file("src/other.rs", &body(5))
        .file("src/query/plan.rs", &body(5));
    let rules = [
        Rule::new("r-size", lines(3, 3)).with_scope(&["**", "!src/query/**"]),
        Rule::new("r-size-query", lines(6, 6)).with_scope(&["src/query/**"]),
    ];
    assert!(judge(&f, None, &rules, &[allow("r-size", "src/other.rs", 5)]).is_ok());
    assert_eq!(
        judge(&f, None, &rules, &[allow("r-size-query", "src/other.rs", 5)]).errors,
        [
            "src/other.rs: r-size-query: allow entry names a file that is not among the scanned sources — remove the entry".to_owned(),
            format!("src/other.rs: r-size: 5 production lines, limit 3 — {ACTION}"),
        ]
    );
}

#[test]
fn no_mod_rs_no_part_files_and_test_locality_honour_the_scope() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("src/legacy/mod.rs", "")
        .file("src/fresh/mod.rs", "")
        .file("src/legacy/part_a.rs", "")
        .file("src/fresh/part_b.rs", "")
        .file(
            "src/legacy/old.rs",
            "fn a() {}\n#[cfg(test)]\nmod t {\n    fn b() {}\n}\n",
        )
        .file(
            "src/fresh/new.rs",
            "fn a() {}\n#[cfg(test)]\nmod t {\n    fn b() {}\n}\n",
        );
    let fresh = ["src/fresh/**"];
    let rules = [
        Rule::new("r-mod", MeasureBuf::NoModRs).with_scope(&fresh),
        Rule::new("r-part", MeasureBuf::NoPartFiles).with_scope(&fresh),
        Rule::new("r-loc", MeasureBuf::TestLocality).with_scope(&fresh),
    ];
    assert_eq!(
        judge(&f, None, &rules, &[]).errors,
        [
            format!("src/fresh/mod.rs: r-mod: mod.rs file — {ACTION}"),
            format!(
                "src/fresh/new.rs: r-loc: 1 inline test module(s) in a production file — {ACTION}"
            ),
            format!("src/fresh/part_b.rs: r-part: part file `part_<letter>.rs` — {ACTION}"),
        ]
    );
    // Контроль: те же правила без области судят и старый каталог.
    let rules = [Rule::new("r-mod", MeasureBuf::NoModRs)];
    assert_eq!(judge(&f, None, &rules, &[]).errors.len(), 2);
}

// --- байты ---

/// Предел ровно в размер файла проходит, на байт меньше — нет; считаются байты файла, а не
/// символы и не строки, и комментарии с тестовым кодом входят в размер.
#[test]
fn the_byte_limit_counts_the_bytes_of_the_whole_file() {
    let f = Fixture::new();
    // `// ж\n`: три байта, кириллица в два байта и перевод строки.
    f.file("src/lib.rs", "pub mod note;\n")
        .file("src/note.rs", "// ж\n");
    let at = |limit: usize| [Rule::new("r-bytes", bytes(limit))];
    // lib.rs — 14 байт.
    assert!(judge(&f, None, &at(14), &[]).is_ok());
    assert_eq!(
        judge(&f, None, &at(13), &[]).errors,
        [format!(
            "src/lib.rs: r-bytes: 14 bytes, limit 13 — {ACTION}"
        )]
    );
    f.file("src/lib.rs", "").file("src/note.rs", "// ж\n");
    assert!(judge(&f, None, &at(6), &[]).is_ok());
    assert_eq!(
        judge(&f, None, &at(5), &[]).errors,
        [format!("src/note.rs: r-bytes: 6 bytes, limit 5 — {ACTION}")]
    );
    // Тестовый код и тестовый файл входят в размер: предел один на файл.
    f.file(
        "src/note.rs",
        "fn a() {}\n#[cfg(test)]\nmod t {\n    fn b() {}\n}\n",
    );
    f.file("tests/it.rs", &"x".repeat(40));
    let errors = judge(&f, None, &at(30), &[]).errors;
    assert_eq!(
        errors,
        [
            format!("src/note.rs: r-bytes: 47 bytes, limit 30 — {ACTION}"),
            format!("tests/it.rs: r-bytes: 40 bytes, limit 30 — {ACTION}"),
        ]
    );
}

/// Один файл — одна мера: у `file-lines` и `file-bytes` под одним файлом два разных правила, и
/// каждое судит своим числом.
#[test]
fn lines_and_bytes_rules_judge_the_same_file_by_their_own_number() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod wide;\n")
        .file("src/wide.rs", &format!("// {}\n", "x".repeat(97)));
    let rules = [
        Rule::new("r-lines", lines(2, 2)),
        Rule::new("r-bytes", bytes(60)).with_scope(&["src/wide.rs"]),
    ];
    assert_eq!(
        judge(&f, None, &rules, &[]).errors,
        [format!(
            "src/wide.rs: r-bytes: 101 bytes, limit 60 — {ACTION}"
        )]
    );
}

/// Долг в байтах — тот же двусторонний храповик: больше записанного — ошибка, меньше — устаревшая
/// запись, тоже ошибка.
#[test]
fn byte_debt_follows_the_two_way_ratchet() {
    let f = Fixture::new();
    f.file("src/lib.rs", "pub mod wide;\n")
        .file("src/wide.rs", &format!("// {}\n", "x".repeat(37)));
    let rules = [Rule::new("r-bytes", bytes(20)).with_scope(&["src/wide.rs"])];
    assert!(judge(&f, None, &rules, &[allow("r-bytes", "src/wide.rs", 41)]).is_ok());
    assert_eq!(
        judge(&f, None, &rules, &[allow("r-bytes", "src/wide.rs", 40)]).errors,
        ["src/wide.rs: r-bytes: 41 bytes, limit 20 — measure 41 is above the recorded 40; fix the violation"]
    );
    assert_eq!(
        judge(&f, None, &rules, &[allow("r-bytes", "src/wide.rs", 50)]).errors,
        ["src/wide.rs: r-bytes: measure 41 is below the recorded 50 — lower the allow entry to 41"]
    );
}
