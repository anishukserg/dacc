use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-red-before-runs",
    title: NonEmptyStr::new("RedBefore исполняет тест до и после починки"),
    slice: crate::slice::s_honest_proofs,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_red_before_claim,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "work land --red-before исполняет названный тест на дереве родителя с наложенными тестовыми файлами коммита и требует неуспеха, а на дереве коммита — успеха; атрибут теста распознаётся точно; тест доказывает отказ для теста, зелёного и до починки."
    ),
);
