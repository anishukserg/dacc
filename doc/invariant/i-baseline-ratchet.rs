use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-baseline-ratchet",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "проверка могла расти поверх baseline, и рост остался бы незамеченным"
        ),
        tests: nonempty![crate::anchor::baseline_slack_is_a_violation],
    }),
    statement: NonEmptyStr::new(
        "Строгая проверка вводится с названным известным долгом: он заморожен путём и мерой в записи rule! реестра, нарушение вне записи и любое отклонение меры — ошибка, и запись обновляется только явным решением (решение 40)."
    ),
    rationale: "Ратчет dacc-rules сверяет текущие нарушения с записями известного долга в точности: рост не легализуется молча, уменьшение фиксируется явно, погашенная запись убирается явно. Его судит шаг калитки rules (якорь baseline-ratchet) тем же кодом вердикта, что и макрос check_crate!() при сборке. Обход опробован тестом baseline_slack_is_a_violation: рост и уменьшение меры рядом с заморозкой — отказ.",
    enforced_by: &[crate::anchor::baseline_ratchet],
    tests: &[crate::anchor::baseline_slack_is_a_violation],
);
