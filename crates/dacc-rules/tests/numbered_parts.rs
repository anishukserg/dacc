//! Мера `NoNumberedParts` на раскладке пилота A (работа w-rule-part-numbered, ADR-2026-068):
//! `part_<цифры>.rs` — нарушение везде, кроме каталогов `*_hardening_tests/`; разрешённый
//! каталог — исключение области правила, а не параметр меры; `part_<буква>.rs` по-прежнему
//! запрещает `NoPartFiles` без исключений.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use dacc_rules::{check_member, AllowEntry, MeasureBuf, Rule, Verdict};

#[path = "support/fixture.rs"]
mod fixture;
use fixture::Fixture;

const ACTION: &str = "fix the violation or record known debt";
const HARDENING: &str = "src/store/engine/stats_hardening_tests";
/// Область, как её пишет проект: все файлы, кроме семейства разрешённых каталогов.
const CARVE_OUT: [&str; 2] = ["**", "!**/*_hardening_tests/**"];

fn numbered() -> MeasureBuf {
    MeasureBuf::parse("no-numbered-parts", "").expect("a valid measure")
}

/// Правила проекта пилота A: `NoPartFiles` без охвата и `NoNumberedParts` с исключением.
fn pilot_a_rules() -> [Rule; 2] {
    [
        Rule::new("r-part", MeasureBuf::NoPartFiles),
        Rule::new("r-numbered", numbered()).with_scope(&CARVE_OUT),
    ]
}

fn judge(f: &Fixture, rules: &[Rule], allow: &[AllowEntry]) -> Verdict {
    check_member(
        Some("engine-c"),
        &f.0,
        std::path::Path::new("src/lib.rs"),
        rules,
        allow,
    )
}

fn allow(rule: &str, path: &str) -> AllowEntry {
    AllowEntry {
        rule: rule.to_owned(),
        path: path.to_owned(),
        measure: 1,
        discharge: "w-rename".to_owned(),
    }
}

/// Раскладка пилота A: `part_01.rs` в семействе разрешён, `part_02.rs` вне его — нарушение,
/// `part_a.rs` в семействе — нарушение `NoPartFiles` (исключение области не покрывает буквы), а
/// `part_1a.rs` и `apart_01.rs` не номерные части.
fn pilot_a_layout() -> Fixture {
    let f = Fixture::new();
    f.file("src/lib.rs", "")
        .file(&format!("{HARDENING}/part_01.rs"), "")
        .file(&format!("{HARDENING}/part_a.rs"), "")
        .file("src/query/part_02.rs", "")
        .file("src/part_1a.rs", "")
        .file("src/apart_01.rs", "");
    f
}

#[test]
fn a_numbered_part_is_legal_only_under_a_hardening_tests_directory() {
    let f = pilot_a_layout();
    let v = judge(&f, &pilot_a_rules(), &[]);
    assert_eq!(
        v.errors,
        [
            format!(
                "src/query/part_02.rs: r-numbered: numbered part file `part_<digits>.rs` — {ACTION}"
            ),
            format!("{HARDENING}/part_a.rs: r-part: part file `part_<letter>.rs` — {ACTION}"),
        ]
    );
    // Правило видит все файлы, кроме семейства: lib.rs, part_02, part_1a и apart_01.
    assert_eq!(v.files, 6);
    assert_eq!(v.scope_files.get("r-numbered"), Some(&4));
}

/// Контроль: то же правило без исключения судит и разрешённый каталог — разрешение живёт в
/// области правила, а не в мере.
#[test]
fn without_the_exclusion_the_family_directory_is_judged_too() {
    let f = pilot_a_layout();
    let rules = [Rule::new("r-numbered", numbered())];
    assert_eq!(
        judge(&f, &rules, &[]).errors,
        [
            format!(
                "src/query/part_02.rs: r-numbered: numbered part file `part_<digits>.rs` — {ACTION}"
            ),
            format!(
                "{HARDENING}/part_01.rs: r-numbered: numbered part file `part_<digits>.rs` — {ACTION}"
            ),
        ]
    );
}

/// Имя — `part_` и одна или больше цифр ASCII, затем `.rs`; ничего другого мера не называет.
#[test]
fn only_part_underscore_ascii_digits_dot_rs_is_a_numbered_part() {
    let f = Fixture::new();
    f.file("src/lib.rs", "");
    let hits = [
        "src/a/part_01.rs",
        "src/part_0.rs",
        "src/part_0123456789.rs",
    ];
    let misses = [
        "src/part_.rs",
        "src/part_a.rs",
        "src/part_1a.rs",
        "src/part_a1.rs",
        "src/part-01.rs",
        "src/Part_01.rs",
        "src/part_01_x.rs",
        "src/xpart_01.rs",
        "src/parts_01.rs",
        // Цифра не ASCII — не номерная часть.
        "src/part_\u{0661}.rs",
    ];
    for path in hits.iter().chain(&misses) {
        f.file(path, "");
    }
    let rules = [Rule::new("r-numbered", numbered())];
    let flagged: Vec<String> = judge(&f, &rules, &[])
        .errors
        .iter()
        .map(|e| e.split(':').next().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(flagged, hits);
}

/// Долг работает как у `NoPartFiles`: запись на нарушающий файл гасит ошибку, запись на файл в
/// разрешённом каталоге — запись на файл, которого правило не сканирует.
#[test]
fn known_debt_covers_a_violation_and_cannot_hide_in_the_excluded_directory() {
    let f = pilot_a_layout();
    let rules = [Rule::new("r-numbered", numbered()).with_scope(&CARVE_OUT)];
    assert!(judge(&f, &rules, &[allow("r-numbered", "src/query/part_02.rs")]).is_ok());
    assert_eq!(
        judge(
            &f,
            &rules,
            &[
                allow("r-numbered", "src/query/part_02.rs"),
                allow("r-numbered", &format!("{HARDENING}/part_01.rs")),
            ]
        )
        .errors,
        [format!(
            "{HARDENING}/part_01.rs: r-numbered: allow entry names a file that is not among the scanned sources — remove the entry"
        )]
    );
    // Файл переименован по смыслу, а запись осталась: запись устарела, как у других мер файла.
    std::fs::remove_file(f.0.join("src/query/part_02.rs")).expect("the file is removed");
    f.file("src/query/plan.rs", "");
    assert_eq!(
        judge(&f, &rules, &[allow("r-numbered", "src/query/part_02.rs")]).errors,
        ["src/query/part_02.rs: r-numbered: allow entry names a file that is not among the scanned sources — remove the entry"]
    );
}
