use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-changelog-upgrade-notes",
    title: NonEmptyStr::new("Раздел Upgrade notes в CHANGELOG.md держится руками: калитка не сверяет его свежесть, а коммит не перепорождает"),
    kind: IntakeKind::Observation,
    source: NonEmptyStr::new("Ревью w-flow-metrics (a-claude-opus, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_upgrade_notes_generated),
);
