use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-surface-derive",
    title: NonEmptyStr::new("dacc-derive: description, README и crate-док — английский без жаргона"),
    slice: crate::slice::s_public_surface_english,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_049),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "Поле description, README и crate-level документация крейта dacc-derive на английском без внутреннего жаргона; команды и коды отказа не переименованы."
    ),
);
