use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-guide-rehearsal",
    title: NonEmptyStr::new("Повторная репетиция руководства перехода на форме после решения 78"),
    slice: crate::slice::s_1_1_0_release,
    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_2026_002, limitation: crate::limitation::l_guide_rehearsal_pre_d1 },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Пробный перевод клона пилота B на дерево выпуска повторяет разделы руководства, которых не касались прежние репетиции: приём ограничения со статусом, снятие работой, отказ живого ограничения после приземления объявляющей работы и обязательный шаг u-1-1-0-limitation-status; GUIDE.md переписан по результату, оговорка о форме до решения снята, числа раздела о репетиции названы заново."),
);
