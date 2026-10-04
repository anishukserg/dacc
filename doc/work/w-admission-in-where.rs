use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-admission-in-where",
    title: NonEmptyStr::new("where сопоставляет права исполнителя с радиусом места"),
    slice: crate::slice::s_executor_admission,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc where --file отвечает допуском исполнителя: радиус места из активных работ сопоставляется с правами профиля, отказ называет причину; обход — попытка взять место выше прав — отвергается атакующим тестом."
    ),
);
