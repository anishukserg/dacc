use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-frozen-open",
    title: NonEmptyStr::new("Открытый срез образца"),
    thrust: crate::thrust::t_frozen,
    outcome: NonEmptyStr::new("В срезе есть работа начатая и работы запланированные."),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Irreversible,
);
