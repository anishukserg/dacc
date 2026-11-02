//! Перепись имён слоёв для реестра на одном фасаде: какие места правятся и какие
//! остаются как есть.

use super::*;

fn facade(text: &str) -> String {
    rewrite(text, "t.rs").unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// Путь, начинающийся с имени слоя, получает путь к слою через фасад.
#[test]
fn a_bare_layer_path_is_rewritten() {
    assert_eq!(
        facade("const _: dacc_core::WorkRef = work::w_a;"),
        "const _: ::dacc::__layers::dacc_core::WorkRef = work::w_a;"
    );
    assert_eq!(
        facade("pub static A: &[&dacc_work::WorkItem] = &[];"),
        "pub static A: &[&::dacc::__layers::dacc_work::WorkItem] = &[];"
    );
}

/// Ведущее `::` не удваивается: путь остаётся с одним.
#[test]
fn a_leading_colon_path_keeps_one_leading_colon() {
    assert_eq!(
        facade("matches!(x, ::dacc_knowledge::DocStatus::SupersededBy(_))"),
        "matches!(x, ::dacc::__layers::dacc_knowledge::DocStatus::SupersededBy(_))"
    );
}

/// Список после `use` правится целиком: слой стоит в начале пути.
#[test]
fn a_use_list_is_rewritten() {
    assert_eq!(
        facade("pub mod adr {\n    use dacc_core::{A, B};\n}\n"),
        "pub mod adr {\n    use ::dacc::__layers::dacc_core::{A, B};\n}\n"
    );
    assert_eq!(
        facade("use ::dacc_core::A;"),
        "use ::dacc::__layers::dacc_core::A;"
    );
}

/// Путь внутри группы — вызова макроса, скобок, массива — тоже в начале пути.
#[test]
fn paths_inside_groups_are_rewritten() {
    assert_eq!(
        facade("const _: () = assert!(dacc_work::f(&x, [dacc_core::A]), \"m\");"),
        "const _: () = assert!(::dacc::__layers::dacc_work::f(&x, [::dacc::__layers::dacc_core::A]), \"m\");"
    );
}

/// Проза в порождённом коде цела: строковые литералы, сырые строки и комментарии не правятся,
/// и документ-комментарий тоже, потому что он — литерал атрибута.
#[test]
fn literals_and_comments_are_untouched() {
    let text = concat!(
        "// dacc_core::X in a comment\n",
        "/// Doc with dacc_work::Y and ::dacc_knowledge::Z.\n",
        "const M: &str = \"dacc_core::X and ::dacc_knowledge::Y\";\n",
        "const R: &str = r#\"use dacc_core::{A, B};\"#;\n",
        "const B: &[u8] = b\"dacc_work::X\";\n",
    );
    assert_eq!(facade(text), text);
    assert_eq!(
        facade("const _: () = assert!(dacc_work::f(), \"dacc_work::f is false\");"),
        "const _: () = assert!(::dacc::__layers::dacc_work::f(), \"dacc_work::f is false\");"
    );
}

/// Не трогается идентификатор, который лишь содержит имя слоя.
#[test]
fn a_longer_identifier_is_untouched() {
    for text in [
        "dacc_core_extra::X",
        "my_dacc_core::X",
        "dacc_corea::X",
        "dacc_work2::X",
        "c_dacc_work::COMPONENT",
        "dacc_rules::Measure::NoModRs",
        "dacc_scan::emit_registry",
    ] {
        assert_eq!(facade(text), text);
    }
}

/// Не трогается идентификатор не в начале пути: сегмент, поле, константа члена рабочего
/// пространства, имя без `::` следом.
#[test]
fn an_identifier_that_does_not_start_a_path_is_untouched() {
    for text in [
        "a::dacc_core",
        "a::dacc_core::X",
        "crate::workspace::dacc_work::COMPONENT",
        "Foo::<T>::dacc_core::X",
        "<T as Tr>::dacc_core::X",
        "self::dacc_work::X",
        "pub const dacc_core: MemberRef = MemberRef::__from_scan(\"dacc-core\");",
        "pub const ALL: &[MemberRef] = &[dacc_core, dacc_work];",
        "let dacc_work = 1;",
        "use dacc_core as core;",
        "x.dacc_core::<u8>()",
    ] {
        assert_eq!(facade(text), text, "{text}");
    }
}

/// Ведущее `::` после служебного слова или знака начинает путь; после имени продолжает его.
#[test]
fn a_leading_colon_after_a_keyword_or_a_sign_starts_a_path() {
    for (text, want) in [
        (
            "fn f() -> ::dacc_core::A {}",
            "fn f() -> ::dacc::__layers::dacc_core::A {}",
        ),
        (
            "match x { 1 => ::dacc_knowledge::DocStatus::Draft, _ => y }",
            "match x { 1 => ::dacc::__layers::dacc_knowledge::DocStatus::Draft, _ => y }",
        ),
        (
            "let v: Vec<::dacc_core::A> = vec![];",
            "let v: Vec<::dacc::__layers::dacc_core::A> = vec![];",
        ),
        ("x as ::dacc_core::A", "x as ::dacc::__layers::dacc_core::A"),
        ("(::dacc_core::A)", "(::dacc::__layers::dacc_core::A)"),
    ] {
        assert_eq!(facade(text), want, "{text}");
    }
}

/// Слой после одиночного `:` — это не `::`: путь, склеенный с двоеточием, получает пробел,
/// иначе `:` и `::` слились бы в другую лексему.
#[test]
fn a_path_glued_to_a_single_colon_gets_a_space() {
    assert_eq!(
        facade("x:dacc_core::T"),
        "x: ::dacc::__layers::dacc_core::T"
    );
}

/// Правка идёт по исходному тексту: расположение, пустые строки и комментарии между лексемами
/// остаются, меняется только имя слоя.
#[test]
fn the_layout_of_the_text_is_kept() {
    let text = "// GENERATED\n\n  use dacc_core::{\n      A, // first\n      B,\n  };\n\n\n";
    assert_eq!(
        facade(text),
        "// GENERATED\n\n  use ::dacc::__layers::dacc_core::{\n      A, // first\n      B,\n  };\n\n\n"
    );
}

/// Текст в кириллице и многобайтовые знаки не сдвигают границы правки.
#[test]
fn multibyte_text_does_not_shift_the_edits() {
    assert_eq!(
        facade("/// Решение «α».\nconst S: &str = \"Ёж — dacc_core::X\"; use dacc_work::Ω;"),
        "/// Решение «α».\nconst S: &str = \"Ёж — dacc_core::X\"; use ::dacc::__layers::dacc_work::Ω;"
    );
}

/// Границы правок берутся по строке и столбцу: перевод строки `\r\n`, табуляция и последняя строка
/// без перевода не сдвигают их.
#[test]
fn line_endings_and_a_last_line_without_one_do_not_shift_the_edits() {
    assert_eq!(
        facade("use dacc_core::A;\r\n\tuse dacc_work::B;\r\nconst X: dacc_knowledge::C = 1;"),
        "use ::dacc::__layers::dacc_core::A;\r\n\tuse ::dacc::__layers::dacc_work::B;\r\nconst X: ::dacc::__layers::dacc_knowledge::C = 1;"
    );
}

/// Текст, который не лексируется, — ошибка скана с именем файла, а не молчаливый пропуск.
#[test]
fn text_that_is_not_lexed_is_an_error() {
    for text in [
        "const S: &str = \"unterminated;\n",
        "fn f() { dacc_core::A ",
        "'",
    ] {
        let error = rewrite(text, "adr.rs").expect_err(text);
        assert!(matches!(error, ScanError::Parse { .. }), "{error:?}");
        assert!(error.to_string().contains("adr.rs"), "{error}");
    }
}

/// Таблица слоёв — ровно те крейты, что называет порождённый код: каждый переписывается.
#[test]
fn every_listed_layer_is_rewritten() {
    for layer in LAYER_CRATES {
        assert_eq!(
            facade(&format!("{layer}::X")),
            format!("::dacc::__layers::{layer}::X")
        );
    }
}
