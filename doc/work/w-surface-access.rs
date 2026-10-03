use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-surface-access",
    title: NonEmptyStr::new("dacc-access: description, README и crate-док — английский без жаргона"),
    slice: crate::slice::s_public_surface_tool_english,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_049),
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "Поле description, README и crate-level документация крейта dacc-access на английском без внутреннего жаргона; команды и коды отказа не переименованы."
    ),
);
