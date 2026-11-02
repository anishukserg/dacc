use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-commit-root-path",
    title: NonEmptyStr::new("Корень дерева в списке путей — не вложенный репозиторий"),
    slice: crate::slice::s_project_start,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_003, violated: NonEmptyStr::new("Отказ nested-repository называет вложенный репозиторий; точка в списке путей — корень самого дерева, а отказ называет его вложенным.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc commit и work done с путём . или ./x в корне дерева не отказывают кодом nested-repository; вложенный репозиторий по-прежнему отказывает по пути в него или к нему, включая sub/., и теперь отказывает и каталог списка (., crates), под которым он лежит вне .gitignore, называя его."),
);
