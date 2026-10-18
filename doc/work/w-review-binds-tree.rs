use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-review-binds-tree",
    title: NonEmptyStr::new("Проверка привязана к проверенному дереву"),
    slice: crate::slice::s_l4_hardening,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_066),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("review! называет коммит или хэш дерева, который проверен; приземление засчитывает проверку, только если приземляемое дерево совпадает с проверенным или отличается лишь файлами самой записи проверки и журнала; иначе отказ review-stale с названием расхождения; тест."),
);
