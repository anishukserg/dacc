use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-surface-changelog",
    title: NonEmptyStr::new("CHANGELOG.md — английский без жаргона"),
    slice: crate::slice::s_public_surface_tool_english,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_049),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "CHANGELOG.md переписан без внутреннего жаргона; порождаемые upgrade notes остаются порождаемыми, коды отказа не переименованы, а пояснены фразой."
    ),
);
