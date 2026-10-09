//! Калибровка на этом репозитории: `check_crate` на `crates/dacc-cli` против замороженного
//! `BASELINE` из `crates/dacc-cli/tests/file_size.rs`, который считает физические строки с
//! бюджетом 500 и для `src`, и для `tests`.
//!
//! Инвариант, не зависящий от правки baseline: production-строк не больше физических, поэтому
//! каждый файл, нарушающий бюджет по production-строкам, обязан быть в baseline, а его мера — не
//! выше записанной. Расхождения печатаются (`--nocapture`).

use dacc_rules::{check_crate, AllowEntry, Measure, Rule};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn cli_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../dacc-cli")
}

/// Записи baseline для `dacc-cli`: путь от каталога крейта → мера.
fn baseline() -> BTreeMap<String, usize> {
    let text = fs::read_to_string(cli_dir().join("tests/file_size.rs")).expect("file_size.rs");
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("\"crates/dacc-cli/") else {
            continue;
        };
        let (path, measure) = rest.split_once("\" => ").expect("baseline row");
        out.insert(
            path.to_owned(),
            measure.trim_end_matches(',').parse().unwrap(),
        );
    }
    out
}

/// Физические строки `.rs` под `src/` и `tests/` крейта, как считает `file_size.rs`.
fn physical(dir: &Path, rel: &str, out: &mut BTreeMap<String, usize>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().into_string().unwrap();
        let path = entry.path();
        if path.is_dir() {
            physical(&path, &format!("{rel}/{name}"), out);
        } else if name.ends_with(".rs") {
            let lines = fs::read_to_string(&path).unwrap().lines().count();
            out.insert(format!("{rel}/{name}"), lines);
        }
    }
}

fn rule(test_limit: usize) -> Vec<Rule> {
    vec![Rule {
        id: "r-file-size".to_owned(),
        measure: Measure::FileLines {
            limit: 500,
            test_limit,
        },
    }]
}

/// Нарушения правила как `путь → мера`, прочитанные из вердикта без записей долга.
fn violations(test_limit: usize) -> BTreeMap<String, usize> {
    let verdict = check_crate(&cli_dir(), &rule(test_limit), &[]);
    assert!(verdict.files > 50, "dacc-cli is scanned: {}", verdict.files);
    let mut out = BTreeMap::new();
    for error in &verdict.errors {
        let (path, rest) = error
            .split_once(": r-file-size: ")
            .unwrap_or_else(|| panic!("{error}"));
        let measure = rest.split(' ').next().unwrap().parse().unwrap();
        out.insert(path.to_owned(), measure);
    }
    out
}

#[test]
fn production_lines_agree_with_the_file_size_baseline() {
    let base = baseline();
    assert!(base.len() >= 3, "baseline rows are read: {base:?}");
    let mut phys = BTreeMap::new();
    physical(&cli_dir().join("src"), "src", &mut phys);
    physical(&cli_dir().join("tests"), "tests", &mut phys);

    // Бюджет file_size.rs: 500 физических и для src, и для tests.
    let strict = violations(500);
    // Правило записи реестра: 500 production-строк, 1000 строк тестового файла.
    let relaxed = violations(1000);

    for (path, measure) in &strict {
        let recorded = base.get(path).unwrap_or_else(|| {
            panic!("{path} is over the budget by production lines ({measure}) but not in BASELINE")
        });
        assert!(
            measure <= recorded,
            "{path}: {measure} > recorded {recorded}"
        );
        assert!(*measure <= phys[path], "{path}: production above physical");
    }
    for (path, measure) in &relaxed {
        assert!(strict.contains_key(path), "{path}");
        assert!(!path.starts_with("tests/") || *measure > 1000, "{path}");
    }
    for (path, recorded) in &base {
        let production = strict.get(path);
        println!(
            "{path}: baseline {recorded}, physical {}, production-or-test measure {}",
            phys[path],
            production.map_or("within 500".to_owned(), ToString::to_string),
        );
    }
    let only_physical: Vec<_> = phys
        .iter()
        .filter(|(path, lines)| **lines > 500 && !strict.contains_key(*path))
        .map(|(path, lines)| format!("{path} ({lines})"))
        .collect();
    println!("over 500 physical lines but within 500 production lines: {only_physical:?}");
    println!(
        "verdict at 500/1000: {:?}",
        relaxed.keys().collect::<Vec<_>>()
    );
}

#[test]
fn the_current_baseline_is_closed_by_allow_entries_at_the_physical_measure() {
    // Для файлов, где production = физические, запись baseline ложится в `dacc.allow`
    // без правок; отличающиеся файлы видны в выводе первого теста.
    let base = baseline();
    let strict = violations(500);
    let entries: Vec<AllowEntry> = strict
        .iter()
        .map(|(path, measure)| AllowEntry {
            rule: "r-file-size".to_owned(),
            path: path.clone(),
            measure: *measure,
            discharge: "w-calibration".to_owned(),
        })
        .collect();
    let verdict = check_crate(&cli_dir(), &rule(500), &entries);
    assert!(verdict.is_ok(), "{:?}", verdict.errors);
    assert!(entries.iter().all(|e| base.contains_key(&e.path)));
}
