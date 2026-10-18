use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-pattern-inventory",
    title: NonEmptyStr::new("Замер PatternInventory"),
    slice: crate::slice::s_rules_generic,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Measure::PatternInventory { pattern, inventory, mode } сверяет вхождения шаблона с закреплённым списком: Exact — равенство, RatchetDown — не растут; рост инвентаря — ручка; тест."),
);
