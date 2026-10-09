//! `check_crate` на крейтах-фикстурах во временных каталогах: каждая мера, каждая строка
//! таблицы храповика §5 и fail-closed.

use dacc_rules::{check_crate, AllowEntry, Measure, Rule, Verdict};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Крейт-фикстура; каталог удаляется вместе с ней.
struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "dacc-rules-fixture-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        Fixture(dir)
    }

    fn file(&self, rel: &str, text: &str) -> &Self {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        self
    }

    fn check(&self, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
        check_crate(&self.0, Path::new("src/lib.rs"), rules, allow)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rule(id: &str, measure: Measure) -> Rule {
    Rule {
        id: id.to_owned(),
        measure,
    }
}

fn size_rule() -> Vec<Rule> {
    vec![rule(
        "r-size",
        Measure::FileLines {
            limit: 10,
            test_limit: 20,
        },
    )]
}

fn allow(rule: &str, path: &str, measure: usize) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure,
        discharge: "w-split".to_owned(),
    }
}

/// Файл из `n` пустых комментариев-строк.
fn lines(n: usize) -> String {
    "//\n".repeat(n)
}

// --- меры: положительные и отрицательные случаи ---

#[test]
fn file_lines_uses_production_lines_and_the_test_limit() {
    let f = Fixture::new();
    f.file("src/ok.rs", &lines(10))
        .file("src/big.rs", &lines(11))
        // 8 production-строк + 30 строк тестового модуля: в бюджете.
        .file(
            "src/cut.rs",
            &format!("{}#[cfg(test)]\nmod t {{\n{}}}\n", lines(8), lines(28)),
        )
        .file("src/helper_tests.rs", &lines(20))
        .file("tests/ok.rs", &lines(20))
        .file("tests/big.rs", &lines(21));
    let v = f.check(&size_rule(), &[]);
    assert_eq!(
        v.errors,
        [
            "src/big.rs: r-size: 11 production lines, limit 10 — fix the violation or record known debt",
            "tests/big.rs: r-size: 21 lines in a test file, test limit 20 — fix the violation or record known debt",
        ]
    );
    assert_eq!(v.files, 6);
    assert!(!v.is_ok());
    assert_eq!(v.render(), v.errors.join("\n"));
}

#[test]
fn no_mod_rs_flags_mod_files_anywhere() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("src/a/mod.rs", "")
        .file("src/b.rs", "")
        .file("tests/common/mod.rs", "");
    let v = f.check(&[rule("r-mod", Measure::NoModRs)], &[]);
    assert_eq!(
        v.errors,
        [
            "src/a/mod.rs: r-mod: mod.rs file — fix the violation or record known debt",
            "tests/common/mod.rs: r-mod: mod.rs file — fix the violation or record known debt",
        ]
    );
}

#[test]
fn no_part_files_matches_exactly_one_letter() {
    let f = Fixture::new();
    f.file("src/part_a.rs", "")
        .file("src/x/part_Z.rs", "")
        .file("src/part_ab.rs", "")
        .file("src/part_.rs", "")
        .file("src/part_1.rs", "")
        .file("src/parts_a.rs", "")
        .file("src/xpart_a.rs", "");
    let v = f.check(&[rule("r-part", Measure::NoPartFiles)], &[]);
    assert_eq!(v.errors.len(), 2, "{:?}", v.errors);
    assert!(v.errors[0].starts_with("src/part_a.rs: r-part: "));
    assert!(v.errors[1].starts_with("src/x/part_Z.rs: r-part: "));
}

#[test]
fn test_locality_flags_inline_test_modules_in_production_files() {
    let inline = "fn a() {}\n#[cfg(test)]\nmod tests {\n}\n";
    let f = Fixture::new();
    f.file("src/bad.rs", inline)
        .file("src/two.rs", &format!("{inline}{inline}"))
        .file("src/out_of_line.rs", "#[cfg(test)]\nmod tests;\n")
        .file("src/plain.rs", "mod tests_helper {}\n")
        .file("src/x_tests.rs", inline)
        .file("src/whole.rs", &format!("#![cfg(test)]\n{inline}"))
        .file("tests/it.rs", inline);
    let v = f.check(&[rule("r-loc", Measure::TestLocality)], &[]);
    assert_eq!(
        v.errors,
        [
            "src/bad.rs: r-loc: 1 inline test module(s) in a production file — fix the violation or record known debt",
            "src/two.rs: r-loc: 2 inline test module(s) in a production file — fix the violation or record known debt",
        ]
    );
}

#[test]
fn pub_mod_count_looks_only_at_the_crate_root() {
    let three = "pub mod a;\npub mod b;\npub mod c;\n";
    let f = Fixture::new();
    f.file("src/lib.rs", three).file(
        "src/other.rs",
        "pub mod a;\npub mod b;\npub mod c;\npub mod d;\n",
    );
    let rules = |max| vec![rule("r-pub", Measure::PubModCount { max })];
    assert!(f.check(&rules(3), &[]).is_ok());
    let v = f.check(&rules(2), &[]);
    assert_eq!(
        v.errors,
        ["src/lib.rs: r-pub: 3 `pub mod` declarations, max 2 — fix the violation or record known debt"]
    );
    // `pub(crate) mod` и объявления под cfg(test) не считаются.
    let g = Fixture::new();
    g.file(
        "src/main.rs",
        "pub(crate) mod a;\npub mod b;\n#[cfg(test)]\npub mod c;\n",
    );
    assert!(g.check(&rules(1), &[]).is_ok());
    assert_eq!(g.check(&rules(0), &[]).errors.len(), 1);
}

// --- храповик: каждая строка таблицы §5 ---

fn ratchet_fixture() -> Fixture {
    let f = Fixture::new();
    f.file("src/big.rs", &lines(15))
        .file("src/small.rs", &lines(3));
    f
}

#[test]
fn ratchet_violation_without_entry_is_an_error() {
    let v = ratchet_fixture().check(&size_rule(), &[]);
    assert_eq!(v.errors.len(), 1);
    assert!(v.errors[0].starts_with("src/big.rs: r-size: 15 production lines, limit 10"));
}

#[test]
fn ratchet_measure_above_the_record_is_an_error() {
    let v = ratchet_fixture().check(&size_rule(), &[allow("r-size", "src/big.rs", 14)]);
    assert_eq!(
        v.errors,
        ["src/big.rs: r-size: 15 production lines, limit 10 — measure 15 is above the recorded 14; fix the violation"]
    );
}

#[test]
fn ratchet_measure_below_the_record_is_an_error_strict() {
    let v = ratchet_fixture().check(&size_rule(), &[allow("r-size", "src/big.rs", 16)]);
    assert_eq!(
        v.errors,
        ["src/big.rs: r-size: measure 15 is below the recorded 16 — lower the allow entry to 15"]
    );
}

#[test]
fn ratchet_exact_record_passes() {
    let v = ratchet_fixture().check(&size_rule(), &[allow("r-size", "src/big.rs", 15)]);
    assert!(v.is_ok(), "{:?}", v.errors);
}

#[test]
fn ratchet_entry_for_a_file_within_the_rule_is_an_error() {
    let entries = [
        allow("r-size", "src/big.rs", 15),
        allow("r-size", "src/small.rs", 12),
    ];
    let v = ratchet_fixture().check(&size_rule(), &entries);
    assert_eq!(
        v.errors,
        ["src/small.rs: r-size: file is within the rule but the allow entry (12) remains — remove the entry"]
    );
}

#[test]
fn ratchet_entry_for_a_missing_file_is_an_error() {
    let entries = [
        allow("r-size", "src/big.rs", 15),
        allow("r-size", "src/gone.rs", 40),
        allow("r-size", "build.rs", 40),
    ];
    let v = ratchet_fixture().check(&size_rule(), &entries);
    assert_eq!(
        v.errors,
        [
            "build.rs: r-size: allow entry names a file that is not among the scanned sources — remove the entry",
            "src/gone.rs: r-size: allow entry names a file that is not among the scanned sources — remove the entry",
        ]
    );
}

#[test]
fn ratchet_matches_by_rule_id_and_path() {
    // Запись другого правила на тот же путь не гасит нарушение.
    let entries = [allow("r-other", "src/big.rs", 15)];
    let rules = vec![size_rule().remove(0), rule("r-other", Measure::NoModRs)];
    let v = ratchet_fixture().check(&rules, &entries);
    assert_eq!(v.errors.len(), 2, "{:?}", v.errors);
    assert!(v.errors[0].starts_with("src/big.rs: r-other: file is within the rule"));
    assert!(v.errors[1].starts_with("src/big.rs: r-size: 15 production lines"));
}

#[test]
fn ratchet_unknown_rule_and_duplicates_are_errors() {
    let entries = [
        allow("r-size", "src/big.rs", 15),
        allow("r-size", "src/big.rs", 15),
        allow("r-ghost", "src/big.rs", 1),
    ];
    let v = ratchet_fixture().check(&size_rule(), &entries);
    assert_eq!(
        v.errors,
        [
            "src/big.rs: r-ghost: allow entry names an unknown rule — remove the entry",
            "src/big.rs: r-size: duplicate allow entry — keep one",
        ]
    );
    let dup = vec![size_rule().remove(0), size_rule().remove(0)];
    let v = ratchet_fixture().check(&dup, &[allow("r-size", "src/big.rs", 15)]);
    assert_eq!(v.errors, [".: r-size: duplicate rule — keep one"]);
}

#[test]
fn ratchet_works_for_the_structural_measures_too() {
    let f = Fixture::new();
    f.file("src/a/mod.rs", "").file("src/b.rs", "");
    let rules = [rule("r-mod", Measure::NoModRs)];
    assert!(f
        .check(&rules, &[allow("r-mod", "src/a/mod.rs", 1)])
        .is_ok());
    assert_eq!(
        f.check(&rules, &[allow("r-mod", "src/a/mod.rs", 2)])
            .errors
            .len(),
        1
    );
    assert_eq!(
        f.check(&rules, &[allow("r-mod", "src/b.rs", 1)])
            .errors
            .len(),
        2
    );
}

#[test]
fn ratchet_row_for_a_malformed_projection_line_is_a_parse_error() {
    // Строка проекции не в формате — ошибка разбора, до проверки крейта.
    assert!(dacc_rules::parse_allow("r-size\tsrc/big.rs\tmany\tw-x\n").is_err());
    assert!(dacc_rules::parse_rules("r-size\tfile-lines\n").is_err());
}

// --- fail-closed и детерминизм ---

#[test]
fn zero_files_is_an_error() {
    let f = Fixture::new();
    let v = f.check(&size_rule(), &[]);
    assert_eq!(v.files, 0);
    assert_eq!(v.errors.len(), 1);
    assert!(v.errors[0].starts_with(".: check: no .rs files found"));
    f.file("src/notes.txt", "x");
    assert_eq!(f.check(&size_rule(), &[]).errors.len(), 1);
    let missing = check_crate(
        &f.0.join("nowhere"),
        Path::new("src/lib.rs"),
        &size_rule(),
        &[],
    );
    assert_eq!(missing.errors.len(), 1);
}

#[test]
fn unreadable_file_is_an_error() {
    let f = Fixture::new();
    f.file("src/ok.rs", &lines(1));
    fs::write(f.0.join("src/bin.rs"), [0xff, 0xfe, 0x00]).unwrap();
    let v = f.check(&size_rule(), &[]);
    assert_eq!(v.errors.len(), 1);
    assert!(v.errors[0].starts_with("src/bin.rs: check: cannot read file"));
}

#[test]
fn unparsable_file_is_an_error_under_any_rule_set() {
    let f = Fixture::new();
    f.file("src/ok.rs", &lines(1))
        .file("src/open.rs", "fn a() { \"never closed\n")
        .file("src/braces.rs", "fn a() {\n");
    for rules in [size_rule(), vec![rule("r-mod", Measure::NoModRs)]] {
        let v = f.check(&rules, &[allow(&rules[0].id, "src/open.rs", 3)]);
        assert_eq!(v.errors.len(), 2, "{:?}", v.errors);
        assert!(v.errors[0].starts_with("src/braces.rs: check: cannot parse file"));
        // Запись на неразбираемый файл не порождает второй, ложной ошибки.
        assert!(v.errors[1].starts_with("src/open.rs: check: cannot parse file"));
    }
}

#[test]
fn walk_covers_nested_directories_sorted_and_the_verdict_is_deterministic() {
    let f = Fixture::new();
    for name in ["z", "a/deep/er", "m"] {
        f.file(&format!("src/{name}.rs"), &lines(11));
    }
    f.file("tests/t/x.rs", &lines(30));
    let first = f.check(&size_rule(), &[]);
    assert_eq!(first.files, 4);
    let mut sorted = first.errors.clone();
    sorted.sort();
    assert_eq!(first.errors, sorted);
    assert!(first.errors[0].starts_with("src/a/deep/er.rs:"));
    assert_eq!(first, f.check(&size_rule(), &[]));
}

// --- корневой файл вне src/ ---

/// Проверка с корнем `root` (путь от каталога крейта).
fn check_root(f: &Fixture, root: &str, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
    check_crate(&f.0, Path::new(root), rules, allow)
}

#[test]
fn a_root_file_in_the_crate_directory_walks_the_whole_crate_directory() {
    let f = Fixture::new();
    f.file("lib.rs", &lines(3))
        .file("adr/big.rs", &lines(15))
        .file("build.rs", &lines(11))
        .file("tests/t.rs", &lines(21))
        .file("notes.txt", "not rust");
    let v = check_root(&f, "lib.rs", &size_rule(), &[]);
    // Все четыре файла видны, пути — от каталога крейта, без префикса `src/`.
    assert_eq!(v.files, 4);
    assert_eq!(
        v.errors,
        [
            "adr/big.rs: r-size: 15 production lines, limit 10 — fix the violation or record known debt",
            "build.rs: r-size: 11 production lines, limit 10 — fix the violation or record known debt",
            "tests/t.rs: r-size: 21 lines in a test file, test limit 20 — fix the violation or record known debt",
        ]
    );
}

#[test]
fn a_root_in_the_crate_directory_takes_the_ratchet_with_crate_relative_paths() {
    let f = Fixture::new();
    f.file("lib.rs", "").file("adr/big.rs", &lines(15));
    let ok = check_root(
        &f,
        "lib.rs",
        &size_rule(),
        &[allow("r-size", "adr/big.rs", 15)],
    );
    assert!(ok.is_ok(), "{:?}", ok.errors);
    let below = check_root(
        &f,
        "lib.rs",
        &size_rule(),
        &[allow("r-size", "adr/big.rs", 16)],
    );
    assert_eq!(
        below.errors,
        ["adr/big.rs: r-size: measure 15 is below the recorded 16 — lower the allow entry to 15"]
    );
    // Запись в старой форме с `src/` на такой крейт — запись на отсутствующий файл.
    let stale = check_root(
        &f,
        "lib.rs",
        &size_rule(),
        &[allow("r-size", "src/big.rs", 15)],
    );
    assert!(stale
        .errors
        .iter()
        .any(|e| e.starts_with("src/big.rs: r-size: allow entry names a file")));
}

#[test]
fn a_root_in_the_crate_directory_skips_target_and_nested_packages() {
    let f = Fixture::new();
    f.file("lib.rs", "")
        .file("target/debug/gen.rs", &lines(99))
        .file("inner/Cargo.toml", "[package]\n")
        .file("inner/src/lib.rs", &lines(99))
        .file("adr/ok.rs", &lines(3));
    let v = check_root(&f, "lib.rs", &size_rule(), &[]);
    assert!(v.is_ok(), "{:?}", v.errors);
    assert_eq!(v.files, 2);
}

#[test]
fn a_root_below_src_walks_that_directory_and_the_crate_tests() {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file("src/bin/big.rs", &lines(15))
        .file("tests/big.rs", &lines(21))
        .file("build.rs", &lines(15));
    // Корень `src/bin/x.rs` сужает обход до `src/bin`; `tests/` крейта остаётся.
    let narrow = check_root(&f, "src/bin/x.rs", &size_rule(), &[]);
    assert_eq!(narrow.files, 2);
    assert!(narrow.errors.iter().all(|e| !e.starts_with("build.rs")));
    // Обычный корень `src/lib.rs`: `build.rs` вне обхода, как и раньше.
    let usual = check_root(&f, "src/lib.rs", &size_rule(), &[]);
    assert_eq!(usual.files, 3);
}

#[test]
fn a_root_outside_the_crate_directory_is_an_error() {
    let f = Fixture::new();
    f.file("src/lib.rs", &lines(1));
    for root in ["../lib.rs", "/etc/lib.rs", "lib.rs/../../x.rs"] {
        let v = check_root(&f, root, &size_rule(), &[]);
        assert!(
            v.errors
                .iter()
                .any(|e| e.contains("crate root file must be")),
            "{root}: {:?}",
            v.errors
        );
    }
}
