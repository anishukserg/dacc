use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-changelog-0-5-2",
    title: NonEmptyStr::new("CHANGELOG.md с заметками к 0.5.2"),
    slice: crate::slice::s_release_0_5_2,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new(
            "CHANGELOG пишется вручную до порождения из реестра upgrade!: потребитель видит, что нового в 0.5.2"
        ),
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "CHANGELOG.md с секцией 0.5.2: публичная поверхность переведена на английский без жаргона; библиотечной миграции нет."
    ),
);
