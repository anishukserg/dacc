use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-part-numbered",
    title: NonEmptyStr::new("Номерные файлы-части в разрешённом каталоге"),
    slice: crate::slice::s_rules_parity,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("NoPartFiles получает каталоги, где part_NN разрешены; part_<буква> запрещены везде; тест."),
);
