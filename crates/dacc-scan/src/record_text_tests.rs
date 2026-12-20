//! Тесты текстового разбора полей записи; перенесены вместе с разбором из
//! `dacc-cli` (работа w-limitation-status-agreement), ожидания те же.

use super::*;

/// Значение читается из поля, а не из подстроки: комментарий с тем же текстом значения не
/// подделывает. Вложенный блочный комментарий снимается целиком: хвост после первого `*/` не
/// читается как код (работа w-record-parsing-hardening).
#[test]
fn fields_come_from_values_not_from_comments() {
    for text in [
        "work!(\"w-001\",\n    // title: NonEmptyStr::new(\"Фальшь\")\n    title: NonEmptyStr::new(\"Настоящее\"),\n);",
        "work!(\"w-001\",\n    /* /* хвост */ title: NonEmptyStr::new(\"Фальшь\"), */\n    title: NonEmptyStr::new(\"Настоящее\"),\n);",
    ] {
        assert_eq!(
            field_value(&record_fields(text), "title"),
            Some("NonEmptyStr::new(\"Настоящее\")"),
            "{text}"
        );
    }
}

/// Секция необязательных полей (ADR-2026-076): `;` кончает значение последнего
/// обязательного поля, а поля секции читаются как обычные; пустая секция и
/// запятая перед `;` ничего не меняют.
#[test]
fn the_optional_section_after_a_semicolon_is_read_like_the_fields() {
    let section = "limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"Заголовок\"),\n    violated: NonEmptyStr::new(\"Расхождение\");\n    status: LimitationStatus::Accepted(NonEmptyStr::new(\"Принято\")),\n);";
    let fields = record_fields(section);
    assert_eq!(
        field_value(&fields, "violated"),
        Some("NonEmptyStr::new(\"Расхождение\")")
    );
    assert_eq!(
        field_value(&fields, "status"),
        Some("LimitationStatus::Accepted(NonEmptyStr::new(\"Принято\"))")
    );
    for empty in [
        "work!(\"w-1\", title: A::new(\"Работа\"), radius: BlastRadius::Local;);",
        "work!(\"w-1\", title: A::new(\"Работа\"), radius: BlastRadius::Local,;);",
        "work!(\"w-1\", title: A::new(\"Работа\"), radius: BlastRadius::Local;,);",
    ] {
        let fields = record_fields(empty);
        assert_eq!(
            field_value(&fields, "radius"),
            Some("BlastRadius::Local"),
            "{empty}"
        );
        assert_eq!(
            field_value(&fields, "title"),
            Some("A::new(\"Работа\")"),
            "{empty}"
        );
    }
}

/// Escape-последовательности строки читаются символами, а не буквами (работа
/// w-record-parsing-hardening).
#[test]
fn string_literal_reads_escape_sequences() {
    assert_eq!(
        string_literal("NonEmptyStr::new(\"a\\nb\\u{410}\"),"),
        Some("a\nb\u{410}".to_owned())
    );
}

/// Сырая строка и символьный литерал читаются как литералы: кавычка, запятая, скобка и `//` в них
/// не размечают запись, а поля за ними не теряются; слово с `r` на конце сырой строкой не
/// начинается, время жизни символом не считается.
#[test]
fn raw_strings_and_char_literals_do_not_split_the_record() {
    let text = "x!(a: r#\"q\" , ) // \"#, b: '\"', c: r\"/* \", d: NonEmptyStr::new(\"2\"), e: for<'a> F);";
    let fields = record_fields(text);
    assert_eq!(field_value(&fields, "a"), Some("r#\"q\" , ) // \"#"));
    assert_eq!(field_value(&fields, "b"), Some("'\"'"));
    assert_eq!(field_value(&fields, "c"), Some("r\"/* \""));
    assert_eq!(field_value(&fields, "d"), Some("NonEmptyStr::new(\"2\")"));
    assert_eq!(field_value(&fields, "e"), Some("for<'a> F"));
    assert_eq!(strip_comments(text), text);
    assert_eq!(
        strip_comments("a: r#\"x\"# // y\nb: bar\"z\" /* w */"),
        "a: r#\"x\"# \nb: bar\"z\" "
    );
}

/// Литерал начинается там, где его начало, и нигде больше.
#[test]
fn a_literal_is_found_only_at_its_start() {
    let chars: Vec<char> = "r#\"a\"#; bar\"b\" '\\n' 'x".chars().collect();
    assert_eq!(skip_literal(&chars, 0), Some(6));
    assert_eq!(skip_literal(&chars, 1), None);
    assert_eq!(skip_literal(&chars, 10), None);
    assert_eq!(skip_literal(&chars, 11), Some(14));
    assert_eq!(skip_literal(&chars, 15), Some(19));
    assert_eq!(skip_literal(&chars, 20), Some(21));
    assert_eq!(skip_literal(&chars, 99), None);
}

/// Вариант перечисления читается по имени: путь перед типом и пробелы вокруг допустимы, любое
/// иное значение — не вариант без полей.
#[test]
fn a_unit_variant_is_read_by_its_name_after_the_type() {
    for (value, expected) in [
        ("Rating::Yes", Some("Yes")),
        ("  dacc::Rating::Indirect ", Some("Indirect")),
        ("dacc_work :: Rating :: No\n", Some("No")),
        ("Rating::Yes(1)", None),
        ("Rating::Yes.into()", None),
        ("Rating::", None),
        ("Rating", None),
        ("Other::Yes", None),
        ("::Rating::Yes", None),
        ("PRESENT", None),
        ("Rating::Yes::Deeper", None),
    ] {
        assert_eq!(unit_variant(value, "Rating"), expected, "{value}");
    }
    assert_eq!(after_enum("Rating::Yes(1)", "Rating"), Some("Yes(1)"));
}
