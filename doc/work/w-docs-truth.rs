use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-docs-truth",
    title: NonEmptyStr::new("Документы описывают инструмент таким, какой он есть"),
    slice: crate::slice::s_docs_truth,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_003,
        limitation: crate::limitation::l_stale_docs,
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "DACC.md не называет реализованные команды будущими; CONTRIBUTING.md показывает трайлер w-slug; GUARANTEES.md не обещает без исполнителя; реестровый крейт наследует линты рабочего пространства."
    ),
);
