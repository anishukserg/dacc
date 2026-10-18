use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-test-paths",
    title: NonEmptyStr::new("Шаблоны тестовых путей — параметр правила"),
    slice: crate::slice::s_rules_parity,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Правило задаёт шаблоны тестовых путей (tests_*.rs, test_*.rs, каталоги *_tests/), по которым FileLines и TestLocality отличают тесты; без параметра — прежнее поведение; тест на раскладке AngaraBase."),
);
