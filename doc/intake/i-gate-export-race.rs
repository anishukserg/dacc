use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-gate-export-race",
    title: NonEmptyStr::new("Каталоги выгрузки дерева проверки (.git/dacc-gate/tree, land, dacc-red-tree) удаляются и выгружаются до взятия блокировки калитки: два одновременных приземления в одном git-каталоге могут подменить друг другу файлы"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Ревью w-attack-count-flake (a-claude-opus, 2026-10-19)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 19),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_gate_export_lock),
);
