use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-tax-inventory",
    title: NonEmptyStr::new("Восемь налогов пилота против механизмов"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "Каждый из восьми налогов пилота nerpa сверен с механизмом: зафиксировано, какие снижены, какие остаются налогом."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
