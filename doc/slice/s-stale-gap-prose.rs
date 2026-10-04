use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-stale-gap-prose",
    title: NonEmptyStr::new("Закрытые зазоры названы закрытыми"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "DACC.md «Architectural balance» и GUARANTEES.md называют зазоры $crate-фасада и предела Toil закрытыми срезами s-facade-single-dependency и s-toil-radius, а не открытыми."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
