use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-dupes-1-1-0",
    title: NonEmptyStr::new("Текстовые копии функций вне тестов: убрать до выпуска 1.1, чтобы в 1.2 база дублей для кода была пустой"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Решение владельца 2026-12-13, бриф d008, раздел «Замер дублей перед 1.1»"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 12, 13),
    due: date!(2026, 12, 20),
    outcome: IntakeOutcome::BecameWork(crate::work::w_dupes_1_1_0),
);
