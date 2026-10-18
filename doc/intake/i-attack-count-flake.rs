use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-attack-count-flake",
    title: NonEmptyStr::new("Калитка однажды насчитала 64 прошедшие атаки при точном поле 60, а прогоны до и после — 60: число атак недетерминировано, причина не найдена"),
    kind: IntakeKind::Observation,
    source: NonEmptyStr::new("Работа w-review-binds-tree (a-claude-sonnet, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_attack_count_flake),
);
