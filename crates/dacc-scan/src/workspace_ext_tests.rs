//! Поле `ext=` снимка: сторонние прямые зависимости с видом и источником.

use super::SourceClass;
use crate::workspace::{parse, Kind};
use crate::ScanError;

fn line(ext: &str) -> String {
    format!("a\ta\ts\tlints=own\tbuild=no\tdeps=b:normal\text={ext}\n")
}

/// Записи читаются тем же разбором, что `deps=`: имя, вид и источник, в порядке снимка.
#[test]
fn external_dependencies_carry_a_kind_and_a_source() {
    let members = parse(
        &line("chrono:normal:registry,chrono:dev:registry,tool:build:git,local:normal:path"),
        "workspace.tsv",
    )
    .unwrap();
    let ext: Vec<_> = members[0]
        .ext
        .iter()
        .flatten()
        .map(|dep| (dep.name.as_str(), dep.kind, dep.source))
        .collect();
    assert_eq!(
        ext,
        [
            ("chrono", Kind::Normal, Some(SourceClass::Registry)),
            ("chrono", Kind::Dev, Some(SourceClass::Registry)),
            ("tool", Kind::Build, Some(SourceClass::Git)),
            ("local", Kind::Normal, Some(SourceClass::Path)),
        ]
    );
    assert!(members[0].deps.iter().all(|dep| dep.source.is_none()));
    assert_eq!(
        parse(&line(""), "workspace.tsv").unwrap()[0].ext,
        Some(Vec::new())
    );
}

/// Негодная запись `ext=` называет причину и строку, а не считается устаревшим снимком.
#[test]
fn a_malformed_external_entry_is_refused() {
    for (ext, needle) in [
        ("chrono:normal", "has no source"),
        ("chrono", "has no kind and no source"),
        ("chrono:normal:cargo", "unknown source `cargo`"),
        ("chrono:peer:registry", "unknown dependency kind `peer`"),
        (":normal:registry", "dependency without a name"),
        ("a:normal:git,,b:dev:git", "empty dependency in `ext=`"),
    ] {
        let error = parse(&line(ext), "workspace.tsv").unwrap_err();
        assert!(!matches!(error, ScanError::StaleSnapshot { .. }), "{ext}");
        let text = error.to_string();
        assert!(text.contains(needle), "{ext}: {text}");
        assert!(text.contains("line 1"), "{ext}: {text}");
    }
    // Поле другого ключа на месте `ext=` — отказ, а не молчаливое чтение.
    let error = parse(
        "a\ta\ts\tlints=own\tbuild=no\tdeps=\textra=\n",
        "workspace.tsv",
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("expected a `ext=` field"),
        "{error}"
    );
}

/// Строка из шести полей — снимок до `ext=` — читается: сторонние зависимости в ней неизвестны
/// (`None`), а устаревшим её называет только проверка записей `third_party!`.
#[test]
fn a_snapshot_without_the_ext_field_is_read() {
    let old = "# порождено cargo dacc emit workspace — не править\n\
        a\ta\ts\tlints=own\tbuild=no\tdeps=b:normal\n";
    let members = parse(old, "workspace.tsv").unwrap();
    assert_eq!(members[0].ext, None);
    assert_eq!(members[0].deps.len(), 1);
}

/// Имя класса и разбор имени обратны друг другу; незнакомое имя класса не даёт.
#[test]
fn the_source_class_name_and_its_parse_are_inverse() {
    for class in [SourceClass::Registry, SourceClass::Git, SourceClass::Path] {
        assert_eq!(SourceClass::from_name(class.name()), Some(class));
    }
    assert_eq!(SourceClass::from_name("sparse"), None);
    assert_eq!(SourceClass::from_name(""), None);
}
