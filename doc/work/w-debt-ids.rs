use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-debt-ids",
    title: NonEmptyStr::new("Модуль debt из файла идентификаторов долга продукта"),
    slice: crate::slice::s_external_debt,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_062),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Ключ debt_ids в dacc.toml; скан порождает модуль debt с константой и статусом на каждый идентификатор; ошибка разбора называет файл и строку; без ключа модуль пуст; тест на фикстуре."
    ),
);
