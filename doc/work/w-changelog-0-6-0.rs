use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-changelog-0-6-0",
    title: NonEmptyStr::new("CHANGELOG.md с заметками к 0.6.0"),
    slice: crate::slice::s_release_0_6_0,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new(
            "CHANGELOG пишется вручную до порождения из реестра upgrade!: потребитель видит, что нового в 0.6.0 и как обновляться"
        ),
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "CHANGELOG.md с секцией 0.6.0: Upgrade notes из реестра upgrade! (типизированный предикат погашения, маркер нормы, право приземления) и проза о новых возможностях."
    ),
);