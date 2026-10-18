use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-required-attr",
    title: NonEmptyStr::new("Замер RequiredAttr"),
    slice: crate::slice::s_rules_generic,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Measure::RequiredAttr { attr } требует атрибут в корне крейта (например запрет unwrap или undocumented_unsafe_blocks); снятие требования — ручка; тест."),
);
