use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-observation-due",
    title: NonEmptyStr::new("Наблюдение обязано иметь срок и истекает, хотя ничего не обещает: честной даты для него нет"),
    kind: IntakeKind::Observation,
    source: NonEmptyStr::new("Переход пилота nerpa на клоне (работа w-pilot-upgrade-guide, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::DecidedBy(crate::adr::adr_2026_069),
);
