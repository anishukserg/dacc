use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-access-new-records",
    title: NonEmptyStr::new("ls, show и refs не знают заявок, компонентов и правил: агент ищет их grep-ом"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Переход пилота nerpa на клоне (работа w-pilot-upgrade-guide, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_access_new_records),
);
