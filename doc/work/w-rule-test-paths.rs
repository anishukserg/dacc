use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-test-paths",
    title: NonEmptyStr::new("Шаблоны тестовых путей — параметр правила"),
    slice: crate::slice::s_rules_parity,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Правило получает поле tests — шаблоны путей, которые оно считает тестами вдобавок к встроенным (каталог tests/, tests.rs, *_tests.rs); их видят FileLines (тестовый предел), TestLocality и production_only мер с шаблоном, мера без различения тестов поле отказывает; добавленный шаблон — ручка ослабления; без поля — прежнее поведение; тест на раскладке AngaraBase (tests_*.rs, test_*.rs, *_tests/)."),
);
