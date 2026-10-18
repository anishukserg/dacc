use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-export-lock",
    title: NonEmptyStr::new("Выгрузка дерева проверки под блокировкой"),
    slice: crate::slice::s_gate_robustness,
    origin: WorkOrigin::Request(crate::intake::i_gate_export_race),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Каталоги выгрузки .git/dacc-gate/tree, land и dacc-red-tree удаляются и выгружаются под той же блокировкой, что и прогон калитки; два одновременных приземления в одном git-каталоге не подменяют друг другу файлы; тест на два параллельных хука."),
);
