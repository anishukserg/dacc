use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-crate-root-attacks",
    title: NonEmptyStr::new("Атака compile_fail в корне крейта (строка лога без имени элемента) не входит в счёт точного пола атак — детерминированный недосчёт"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Ревью w-attack-count-flake (a-claude-opus, 2026-10-19)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 19),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_crate_root_attacks),
);
