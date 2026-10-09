use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-investigation-no-code",
    specification: crate::rfc::rfc_2026_002,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "добавить поле lands_code в происхождение Inquiry — исследование уехало бы в main кодом"
        ),
        tests: nonempty![crate::anchor::attack_inquiry_lands_code],
    }),
    statement: NonEmptyStr::new(
        "Исследование не имеет поля, объявляющего приземление кода."
    ),
    rationale: "У WorkOrigin::Inquiry нет поля приземления кода: поле есть только у вывода lands_code(), и исследование, уезжающее в main, невыразимо. Обход опробован атакой attack-inquiry-lands-code (E0559 — неизвестное поле) с позитивным контролем control-inquiry-timeboxed.",
    enforced_by: &[crate::anchor::work_origin],
    tests: &[
        crate::anchor::attack_inquiry_lands_code,
        crate::anchor::control_inquiry_timeboxed,
    ],
);
