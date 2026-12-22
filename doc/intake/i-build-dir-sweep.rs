use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-build-dir-sweep",
    title: NonEmptyStr::new("Встроить в dacc чистку каталога сборки по журналу использования"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Просьба владельца 2026-12-22: встроить чистку каталога сборки (образец — cargo-sweep); устройство — решение 86"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 12, 22),
    due: date!(2027, 1, 31),
    outcome: IntakeOutcome::DecidedBy(crate::adr::adr_2026_086),
);
