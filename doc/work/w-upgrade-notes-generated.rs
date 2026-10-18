use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-upgrade-notes-generated",
    title: NonEmptyStr::new("Upgrade notes в CHANGELOG порождаются"),
    slice: crate::slice::s_intake_followups,
    origin: WorkOrigin::Request(crate::intake::i_changelog_upgrade_notes),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Раздел Upgrade notes CHANGELOG.md порождается из записей upgrade! генератором DACC, коммит перепорождает его, калитка сверяет свежесть; тест."),
);
