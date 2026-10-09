use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-defect-origin",
    title: NonEmptyStr::new("Происхождение Defect без записи ограничения"),
    slice: crate::slice::s_one_commit_work,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_063),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "WorkOrigin::Defect { specification, violated } — починка дефекта без отдельной записи limitation!; требует RedBefore как Divergence; Divergence остаётся для перечисляемых ограничений; атака и контроль; шаг upgrade!."
    ),
);
