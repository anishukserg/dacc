//! Тесты разбора формы статуса ограничения; перенесены вместе с разбором из
//! `dacc-cli` (работа w-limitation-status-agreement), ожидания те же.

use super::*;

fn record(section: &str) -> String {
    format!(
        "dacc_work::limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"Заголовок\"),\n    \
         violated: NonEmptyStr::new(\"Расхождение\"){section}\n);"
    )
}

fn accepted(reason: &str) -> StatusForm {
    StatusForm::Accepted(Some(reason.to_owned()))
}

fn resolved(work: &str) -> StatusForm {
    StatusForm::Resolved(work.to_owned())
}

fn form_of(section: &str) -> Option<StatusForm> {
    limitation_status_form(&record(section))
}

/// Статус читается из текста поля после `;`: три литеральные формы называют
/// свой статус, запись без секции живая, любое иное выражение — `None`, а не
/// живое: компилятор мог бы видеть в нём принятое. Пустая причина литеральной
/// формы оставляет статус принятым: форма названа, а запись с пустой причиной не
/// собирается вовсе.
#[test]
fn only_a_literal_form_names_the_status() {
    assert_eq!(
        form_of(
            ";\n    status: LimitationStatus::Accepted(NonEmptyStr::new(\"не чиним; цена, выше\"))"
        ),
        Some(accepted("не чиним; цена, выше"))
    );
    assert_eq!(
        form_of(";\n    status: LimitationStatus::Resolved(crate::work::w_fix_x)"),
        Some(resolved("w-fix-x"))
    );
    for section in [
        "",
        ";",
        "; status: LimitationStatus::Live",
        "\n    // status: LimitationStatus::Accepted(NonEmptyStr::new(\"фальшь\"))",
    ] {
        assert_eq!(form_of(section), Some(StatusForm::Live), "{section:?}");
    }
    assert_eq!(
        form_of("; status: LimitationStatus::Accepted(NonEmptyStr::new(\" \"))"),
        Some(StatusForm::Accepted(None))
    );
}

/// Перенос и пробелы между частями формы, висячие запятые rustfmt и скобки
/// в причине форму не ломают.
#[test]
fn a_literal_form_may_be_wrapped_like_rustfmt_wraps_it() {
    assert_eq!(
        form_of(
            ";\n    status: LimitationStatus::Accepted(\n        NonEmptyStr::new(\n            \"причина (со скобкой) и \\\"кавычкой\\\"\",\n        ),\n    )"
        ),
        Some(accepted("причина (со скобкой) и \"кавычкой\""))
    );
    assert_eq!(
        form_of(
            ";\n    status: LimitationStatus::Resolved(\n        crate::work::w_1_1_0_x,\n    )"
        ),
        Some(resolved("w-1-1-0-x"))
    );
}

/// Путь перед типом формы не меняет: разбор читает имя типа и варианта, а не
/// вычисляет путь. Так пишут записи на фасаде `dacc` и на слоях `dacc_work` и
/// `dacc_core`, а выражение вокруг пути остаётся за пределами формы. Тип-тень с
/// тем же именем разбор текста от настоящего не отличит: её ловит утверждение,
/// которое скан порождает по классу (работа w-limitation-status-agreement).
#[test]
fn a_path_before_the_type_does_not_change_the_form() {
    let reason = "не чиним; (цена) выше";
    for (status_path, string_path) in [
        ("LimitationStatus", "NonEmptyStr"),
        ("dacc::LimitationStatus", "dacc::NonEmptyStr"),
        ("dacc_work::LimitationStatus", "dacc_core::NonEmptyStr"),
        ("dacc_work :: LimitationStatus", "crate :: x :: NonEmptyStr"),
        ("a::b::c::LimitationStatus", "d::e::NonEmptyStr"),
    ] {
        assert_eq!(
            form_of(&format!(
                ";\n    status: {status_path}::Accepted({string_path}::new(\"{reason}\"))"
            )),
            Some(accepted(reason)),
            "{status_path} {string_path}"
        );
        assert_eq!(
            form_of(&format!(";\n    status: {status_path}::Live")),
            Some(StatusForm::Live),
            "{status_path}"
        );
        assert_eq!(
            form_of(&format!(
                ";\n    status: {status_path}::Resolved(crate::work::w_fix_x)"
            )),
            Some(resolved("w-fix-x")),
            "{status_path}"
        );
    }
}

/// Всё, что не одна из трёх форм, — `None`: компилятор видит в таком значении
/// принятое или снятое, а разбор выражений не вычисляет. Причина не строковым
/// литералом и работа не путём `crate::work::w_…` — тоже.
#[test]
fn any_other_expression_is_not_a_form() {
    let accepted = "LimitationStatus::Accepted(NonEmptyStr::new(\"x\"))";
    for value in [
        "HIDDEN".to_owned(),
        format!("if true {{ {accepted} }} else {{ LimitationStatus::Live }}"),
        format!("{{ {accepted} }}"),
        "if false { LimitationStatus::Live } else { LimitationStatus::Live }".to_owned(),
        // Ведущий `::`, пробел внутри идентификатора пути, чужой тип, псевдоним
        // без слова `LimitationStatus` и чужой конструктор — не формы.
        "::dacc::LimitationStatus::Live".to_owned(),
        "dacc _work::LimitationStatus::Live".to_owned(),
        "Hidden::Accepted(NonEmptyStr::new(\"x\"))".to_owned(),
        "LimitationStatus::Accepted(other::new(\"x\"))".to_owned(),
        "LimitationStatus::Accepted(dacc::Other::new(\"x\"))".to_owned(),
        "dacc::LimitationStatus::Resolved(dacc::crate::work::w_x)".to_owned(),
        "LimitationStatus::Live.clone()".to_owned(),
        "LimitationStatus::Accepted(REASON)".to_owned(),
        "LimitationStatus::Accepted(NonEmptyStr::new(REASON))".to_owned(),
        "LimitationStatus::Accepted(NonEmptyStr::new(\"a\" + \"b\"))".to_owned(),
        "LimitationStatus::Accepted(nonempty_str!(\"x\"))".to_owned(),
        "LimitationStatus::Accepted(NonEmptyStr::new(r\"x\"))".to_owned(),
        "LimitationStatus::Accepted(NonEmptyStr::new(\"x\"), 1)".to_owned(),
        "LimitationStatus::Resolved(WORK)".to_owned(),
        "LimitationStatus::Resolved(crate::work::fix_x)".to_owned(),
        "LimitationStatus::Resolved(crate::work::w_)".to_owned(),
        "LimitationStatus::Resolved(crate::slice::w_x)".to_owned(),
        "LimitationStatus::Resolved(other::crate::work::w_x)".to_owned(),
        "LimitationStatus::Resolved(crate::work::w_x.into())".to_owned(),
        "LimitationStatus::Archived".to_owned(),
        "LimitationStatus::Lively".to_owned(),
        String::new(),
    ] {
        assert_eq!(
            form_of(&format!(";\n    status: {value}")),
            None,
            "{value:?}"
        );
    }
}

/// Класс называет вариант `LimitationStatusClass`, который порождённое утверждение
/// сверяет с компилятором; причина и работа в класс не входят.
#[test]
fn the_class_names_the_variant_without_its_payload() {
    assert_eq!(StatusForm::Live.class(), "Live");
    assert_eq!(StatusForm::Accepted(None).class(), "Accepted");
    assert_eq!(StatusForm::Resolved("w-x".to_owned()).class(), "Resolved");
}
