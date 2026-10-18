use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-new-records",
    title: NonEmptyStr::new("ls, show и refs знают заявки, компоненты и правила"),
    slice: crate::slice::s_intake_followups,
    origin: WorkOrigin::Request(crate::intake::i_access_new_records),
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc ls/show/refs выдают записи intake!, component!, rule! в тексте и JSON; тест."),
);
