use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-review-snapshot-ref",
    title: NonEmptyStr::new("Снимок, названный в reviewed, — висячий коммит git stash create: сборка мусора может удалить его до приземления; нужна ссылка, держащая проверенный коммит"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Ревью w-review-binds-tree (a-claude-opus, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_review_snapshot_ref),
);
