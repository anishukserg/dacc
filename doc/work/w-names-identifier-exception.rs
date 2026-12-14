use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-names-identifier-exception",
    title: NonEmptyStr::new("Щель стража имён: исключение перечня границы идёт идентификаторами, а не файлами"),
    slice: crate::slice::s_1_2_0_names_identifiers,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_081),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Исключение в doc/names-boundary.txt освобождает только идентификаторы границы: файл из перечня с другим именем проекта в тексте — нарушение, тест это держит; перечень входит в защищённые файлы; tools/agent/card-reviewer.md несёт формулировку «правка перечня или любого из 17 его файлов — новых имён и путей нет, граница не сдвинута вперёд»"),
);
