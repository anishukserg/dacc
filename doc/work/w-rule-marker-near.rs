use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-marker-near",
    title: NonEmptyStr::new("Замер MarkerNear"),
    slice: crate::slice::s_rules_generic,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Measure::MarkerNear { pattern, marker, window } требует пометку-комментарий в пределах окна у каждого вхождения шаблона; удлинение окна и снятие маркера — ручки; тест на крейте-фикстуре."),
);
