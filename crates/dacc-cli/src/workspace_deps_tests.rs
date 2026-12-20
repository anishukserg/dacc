use super::*;
use crate::json_read;

#[test]
fn the_kind_of_a_dependency_comes_from_the_metadata_field() {
    for (text, kind) in [
        (r#"{"name": "a", "kind": null}"#, Kind::Normal),
        (r#"{"name": "a", "kind": "build"}"#, Kind::Build),
        (r#"{"name": "a", "kind": "dev"}"#, Kind::Dev),
    ] {
        assert_eq!(
            Kind::of(&json_read::parse(text).unwrap()),
            Ok(kind),
            "{text}"
        );
    }
    // Незнакомый или отсутствующий вид — отказ, а не молчаливая подмена.
    for text in [r#"{"name": "a", "kind": "peer"}"#, r#"{"name": "a"}"#] {
        Kind::of(&json_read::parse(text).unwrap()).expect_err(text);
    }
}

#[test]
fn the_source_class_comes_from_the_metadata_field() {
    for (text, class) in [
        (r#"{"source": null}"#, SourceClass::Path),
        (
            r#"{"source": "registry+https://github.com/rust-lang/crates.io-index"}"#,
            SourceClass::Registry,
        ),
        (
            r#"{"source": "sparse+https://index.crates.io/"}"#,
            SourceClass::Registry,
        ),
        (
            r#"{"source": "git+https://example.org/x?branch=main#abc"}"#,
            SourceClass::Git,
        ),
    ] {
        assert_eq!(
            SourceClass::of(&json_read::parse(text).unwrap()),
            Ok(class),
            "{text}"
        );
    }
    // Незнакомый или отсутствующий источник — отказ, а не молчаливый класс.
    for text in [r#"{"source": "ftp+x"}"#, r#"{"source": 7}"#, "{}"] {
        SourceClass::of(&json_read::parse(text).unwrap()).expect_err(text);
    }
}

/// Один обход отдаёт имя, вид и источник каждой зависимости; изъян метаданных — отказ.
#[test]
fn dependencies_are_read_once_with_kind_and_source() {
    let package = json_read::parse(
        r#"{"dependencies": [
            {"name": "a", "kind": null, "source": null},
            {"name": "serde", "kind": "dev", "source": "registry+https://x"}]}"#,
    )
    .unwrap();
    let found = dependencies(&package).unwrap();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].name, "a");
    assert_eq!(found[0].source, SourceClass::Path);
    assert_eq!((found[1].name, found[1].kind), ("serde", Kind::Dev));
    for broken in [
        "{}",
        r#"{"dependencies": [{"kind": null, "source": null}]}"#,
        r#"{"dependencies": [{"name": "a", "source": null}]}"#,
        r#"{"dependencies": [{"name": "a", "kind": null}]}"#,
    ] {
        dependencies(&json_read::parse(broken).unwrap()).expect_err(broken);
    }
}
