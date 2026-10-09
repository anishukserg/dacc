use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-journal-append-only",
    specification: crate::rfc::rfc_2026_002,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "переписать или удалить записанное событие журнала — история потеряла бы событие молча"
        ),
        tests: nonempty![crate::anchor::journal_append_only_enforced],
    }),
    statement: NonEmptyStr::new(
        "Событие журнала не изменяется после записи; состояние — свёртка."
    ),
    rationale: "Журнал — одна append-only запись (решение 43): калитка сверяет закоммиченную версию как префикс и отвергает изменённые и удалённые события, а состояние работы порождается свёрткой событий, а не полем записи. Обход опробован тестом journal-append-only-enforced: изменение и удаление записанного события отвергаются калиткой.",
    enforced_by: &[crate::anchor::work_state_from_fold],
    tests: &[
        crate::anchor::journal_append_only_enforced,
        crate::anchor::tree_hash_evidence,
    ],
);
