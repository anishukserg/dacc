use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-upgrade-steps-shipped",
    title: NonEmptyStr::new("Шаги перехода поставляются с инструментом"),
    slice: crate::slice::s_release_1_1_0,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("cargo dacc upgrade называет проекту шаги перехода между выпусками DACC; вне репозитория DACC он отвечает no upgrade steps с кодом 0, потому что записи лежат только в реестре DACC, а show их не находит. Пробный перевод пилота B упёрся в это первым шагом.") },
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc upgrade и cargo dacc show работают с шагами DACC в любом дереве: записи поставляются с инструментом, и в дереве пилота B upgrade 0.6.0 1.1.0 называет те же шаги, что в DACC. Без слов диапазон идёт от закрепления дерева до инструмента, флаг --registry читает собственные записи проекта, а свежесть поставляемых записей держит тест."),
);
