use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-ref-closed-constructor",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "вызвать __from_scan в тексте реестра — подделать ссылку на несуществующее"
        ),
        tests: nonempty![crate::anchor::scan_constructor_rejected],
    }),
    statement: NonEmptyStr::new(
        "Ссылку нельзя собрать конструктором: поле закрыто, а конструктор скана в тексте реестра отвергается сканом."
    ),
    rationale: "Константы ссылок конструируются только сканом: поле типа закрыто, а имена конструкторов названы в BYPASS_IDENTS и отвергаются в тексте реестра — в отличие от порождённого кода, где они легитимны. Обход опробован тестом scan-constructor-rejected: ручной __from_scan в записи реестра отвергается с именем причины.",
    enforced_by: &[crate::anchor::bypass_idents],
    tests: &[crate::anchor::scan_constructor_rejected],
);
