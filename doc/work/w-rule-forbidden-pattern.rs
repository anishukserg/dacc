use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-forbidden-pattern",
    title: NonEmptyStr::new("Замер ForbiddenPattern"),
    slice: crate::slice::s_rules_generic,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Measure::ForbiddenPattern { pattern, scope, production_only } запрещает шаблон лексем вне комментариев и строк в области; известный долг — файл с числом вхождений; ослабление — ручка; атака и контроль; тест на крейте-фикстуре."),
);
