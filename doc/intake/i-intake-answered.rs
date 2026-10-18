use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-intake-answered",
    title: NonEmptyStr::new("У IntakeOutcome нет исхода «отвечено инвариантом» или «решено иначе»: такие заявки записываются как Rejected"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Переход пилота nerpa на клоне (работа w-pilot-upgrade-guide, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::DecidedBy(crate::adr::adr_2026_069),
);
