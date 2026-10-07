use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rfc-work-active",
    title: NonEmptyStr::new("RFC-0002 поднят до Active"),
    slice: crate::slice::s_work_layer_active,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_002),
    taxon: taxon!(Subsystem, Knowledge),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Статус rfc-2026-002 поднят из Draft в Active после сверки цели, пяти инвариантов и схем выхода; сайт перегенерирован без расхождений"),
);
