use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-where-by-component",
    title: NonEmptyStr::new("where --file отвечает по компоненту"),
    slice: crate::slice::s_component_completeness,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_056),
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "where --file для любого файла члена рабочего пространства называет компонент, подсистему и владельца из записи component!, а не из документов, цитирующих якоря; тест на файл без якоря."
    ),
);
