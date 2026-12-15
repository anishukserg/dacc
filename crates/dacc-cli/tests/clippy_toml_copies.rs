//! Копии `clippy.toml` в `doc/` и `examples/` — корневой файл без
//! `excessive-nesting-threshold`: порождённый `derived.rs` реестров вложен
//! глубже порога стандарта, а замороженные образцы менять нельзя. Копия не
//! должна молча разойтись с корнем: другой порог или пропавшая строка в одной
//! из них — отказ.

use std::fs;
use std::path::{Path, PathBuf};

/// Строка, которой копии отличаются от корня.
const DROPPED: &str = "excessive-nesting-threshold";

/// Копии и причина, по которой каждая нужна.
const COPIES: [&str; 2] = ["doc/clippy.toml", "examples/clippy.toml"];

/// Содержательные строки файла без комментариев; `dropped` — без строки порога вложенности.
fn lines(text: &str, dropped: bool) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter(|line| !(dropped && line.starts_with(DROPPED)))
        .collect()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .components()
        .collect()
}

#[test]
fn every_copy_is_the_root_file_without_the_nesting_threshold() {
    let root = root();
    let source = fs::read_to_string(root.join("clippy.toml")).expect("корневой clippy.toml");
    assert!(
        lines(&source, false)
            .iter()
            .any(|line| line.starts_with(DROPPED)),
        "в корне нет {DROPPED}: нечего снимать"
    );
    let expected = lines(&source, true);
    for copy in COPIES {
        let text = fs::read_to_string(root.join(copy)).unwrap_or_else(|e| panic!("{copy}: {e}"));
        assert_eq!(lines(&text, false), expected, "{copy} разошёлся с корнем");
    }
}

#[test]
fn a_changed_threshold_or_a_kept_nesting_line_is_a_difference() {
    let source = "# шапка\nexcessive-nesting-threshold = 4\ntoo-many-arguments-threshold = 6\n";
    let expected = lines(source, true);
    assert_eq!(expected, ["too-many-arguments-threshold = 6"]);
    assert_ne!(lines("too-many-arguments-threshold = 7\n", false), expected);
    assert_ne!(
        lines(source, false),
        expected,
        "оставленная строка порога — отличие"
    );
    assert_eq!(
        lines(
            "# другая шапка\n\ntoo-many-arguments-threshold = 6\n",
            false
        ),
        expected
    );
}
