use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-members-glob",
    title: NonEmptyStr::new("Члены охвата по шаблону имени"),
    slice: crate::slice::s_rules_language,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_070),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("members берёт шаблоны имён (* и ?, ! исключает); каждый элемент выбирает члена снимка, иначе отказ скана; ручки members narrowed и members changed по тексту, как у области; тест: новый крейт движка попадает под правило без правки записи."),
);
