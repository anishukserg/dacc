use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-knowledge-invariants",
    title: NonEmptyStr::new("Инварианты RFC-0001: ссылки, замещение, миграция, разметка"),
    slice: crate::slice::s_contract_invariants,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_001),
    taxon: taxon!(Subsystem, Knowledge),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Семь инвариантов RFC-0001 — живые ссылки, отделение замещённого, закрытый конструктор ссылки, сверка классификации, миграция ломающего решения, разметка любого элемента, ошибка разметки на месте — имеют записи invariant! с живыми якорями и статусом Enforced."
    ),
);
