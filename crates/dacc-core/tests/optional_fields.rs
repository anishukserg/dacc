//! Объявление необязательных полей записи (форма записей, ADR-2026-076):
//! структура со значением по умолчанию у каждого поля и константа `NONE`, на
//! которой макрос записи строит запись через `..NONE`.
#![expect(
    clippy::items_after_statements,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]

dacc_core::optional_fields! {
    /// Структура без полей: так объявлены необязательные поля сейчас.
    EmptyOptional {}
    /// Структура с полями: так её объявит работа, прибавляющая поле.
    SampleOptional {
        /// Текст причины; по умолчанию не задан.
        reason: Option<&'static str> = None,
        /// Предел; по умолчанию три.
        limit: usize = 3,
    }
}

/// `NONE` несёт значения по умолчанию всех полей.
#[test]
fn none_carries_the_default_of_every_field() {
    assert_eq!(SampleOptional::NONE.reason, None);
    assert_eq!(SampleOptional::NONE.limit, 3);
    assert_eq!(EmptyOptional::NONE, EmptyOptional {});
}

/// Запись `..NONE` меняет названное поле и оставляет умолчание остальных, как
/// раскрывается секция после `;` в макросе записи.
#[test]
fn struct_update_from_none_sets_only_the_named_field() {
    let section = SampleOptional {
        reason: Some("принято"),
        ..SampleOptional::NONE
    };
    assert_eq!(section.reason, Some("принято"));
    assert_eq!(section.limit, 3);
    assert_ne!(section, SampleOptional::NONE);
}

/// `NONE` — константа: годится в `static` записи и в `const`-контексте.
#[test]
fn none_is_usable_in_a_static() {
    static SECTION: SampleOptional = SampleOptional {
        limit: 7,
        ..SampleOptional::NONE
    };
    assert_eq!(SECTION.limit, 7);
    assert_eq!(format!("{:?}", EmptyOptional::NONE), "EmptyOptional");
}

/// Помощник макросов записей: без полей — `NONE`, с полями — `NONE` с заданными
/// полями, в `static` и без `..NONE`, на который жалуется clippy.
#[test]
fn the_section_helper_builds_none_or_the_named_fields() {
    assert_eq!(
        dacc_core::__optional_section!(SampleOptional),
        SampleOptional::NONE
    );
    assert_eq!(
        dacc_core::__optional_section!(SampleOptional;),
        SampleOptional::NONE
    );
    let set = dacc_core::__optional_section!(SampleOptional; reason: Some("причина"), limit: 5,);
    assert_eq!(set.reason, Some("причина"));
    assert_eq!(set.limit, 5);
    static SECTION: SampleOptional = dacc_core::__optional_section!(SampleOptional; limit: 9);
    assert_eq!(SECTION.limit, 9);
    assert_eq!(SECTION.reason, None);
}
