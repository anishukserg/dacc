use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-anchor-any-item",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "разметка вложенного или методного элемента могла молча не собраться сканом"
        ),
        tests: nonempty![crate::anchor::markup_any_item_enforced],
    }),
    statement: NonEmptyStr::new(
        "Разметка применима к любому элементу, допускающему атрибут, включая методы трейтов и элементы внутри функций."
    ),
    rationale: "Атрибут doc_anchor проходит элемент неизменённым и допустим на любом элементе, который носит атрибуты, а скан разметки обходит и верхние, и вложенные элементы, и элементы impl и трейтов. Обход опробован тестом markup-any-item-enforced: разметка поля, функции внутри функции и метода собирается, и пропавшая константа краснеет.",
    enforced_by: &[crate::anchor::markup_any_item],
    tests: &[crate::anchor::markup_any_item_enforced],
);
