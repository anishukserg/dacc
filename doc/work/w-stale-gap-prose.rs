use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-stale-gap-prose",
    title: NonEmptyStr::new("Закрытые зазоры названы закрытыми в прозе"),
    slice: crate::slice::s_stale_gap_prose,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new(
            "Устаревшая проза после закрытия срезов s-facade-single-dependency и s-toil-radius: оба зазора ещё названы открытыми."
        ),
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "DACC.md «Architectural balance» и GUARANTEES.md описывают зазоры $crate-фасада и предела Toil закрытыми срезами, а не бэклогом."
    ),
);
