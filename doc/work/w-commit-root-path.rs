use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-commit-root-path",
    title: NonEmptyStr::new("Корень дерева в списке путей — не вложенный репозиторий"),
    slice: crate::slice::s_project_start,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("Отказ nested-repository называет вложенный репозиторий; точка в списке путей — корень самого дерева, а отказ называет его вложенным.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc commit, work done и review snapshot с путём . в корне дерева не отказывают кодом nested-repository, а настоящий вложенный репозиторий по-прежнему отказывает и при пути . внутри своего каталога."),
);
