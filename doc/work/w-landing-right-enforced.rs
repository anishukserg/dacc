use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-landing-right-enforced",
    title: NonEmptyStr::new("Право приземления исполняется командой work land"),
    slice: crate::slice::s_supervision_findings,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_003,
        limitation: crate::limitation::l_landing_right_unenforced,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "work land сверяет приземление с правом landing профиля DACC_EXECUTOR и отказывает кодом landing-denied, когда право отсутствует; сценарий покрывает отказ без профиля, отказ без права и разрешение с правом."
    ),
);