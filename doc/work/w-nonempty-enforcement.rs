use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-nonempty-enforcement",
    title: NonEmptyStr::new("Схема не допускает пустых доказательств"),
    slice: crate::slice::s_registry_integrity,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_empty_enforcement,
    },
    taxon: taxon!(Subsystem, Knowledge),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Тесты Enforced::Adversarial и Invariant непусты по типу; совпадение атаки и контроля гарантии не собирается; NonEmptyStr отвергает пробельные символы Unicode; атаки с кодами ошибок; шаг upgrade! для изменения схемы."
    ),
);
