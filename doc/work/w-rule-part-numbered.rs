use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-part-numbered",
    title: NonEmptyStr::new("Номерные файлы-части только в разрешённых каталогах"),
    slice: crate::slice::s_rules_parity,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Мера NoNumberedParts: файл part_<цифры>.rs — нарушение; разрешённые каталоги — исключения области правила (охват w-rule-scope), и новое исключение — ручка scope narrowed; part_<буква> по-прежнему запрещает NoPartFiles везде; тест на раскладке AngaraBase (*_mutation_hardening_tests/)."),
);
