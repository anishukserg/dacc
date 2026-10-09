use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-target-isolation",
    title: NonEmptyStr::new("Каталог сборки калитки — на выгрузку"),
    slice: crate::slice::s_gate_and_ci,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_gate_shared_target,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Выгрузка приземления собирается в собственный каталог сборки, отдельный от выгрузки коммита; тест приземляет более ранний коммит, затем проверяет новое дерево и требует, чтобы бинарник тестов нёс код нового дерева."
    ),
);
