use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-tests-temp-leak",
    title: NonEmptyStr::new("Каталоги сценариев тестов dacc копятся во временном каталоге системы"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Решение владельца 2026-12-22: каталоги сценариев тестов dacc копятся во временном каталоге системы (около 32 ГБ за неделю) — малая работа 1.2, только тесты"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 12, 22),
    due: date!(2027, 1, 31),
    outcome: IntakeOutcome::BecameWork(crate::work::w_tests_temp_leak),
);
