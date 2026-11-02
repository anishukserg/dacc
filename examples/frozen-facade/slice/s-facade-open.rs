use dacc::{BlastRadius, NonEmptyStr};

dacc::slice!("s-facade-open",
    title: NonEmptyStr::new("Открытый срез образца фасада"),
    thrust: crate::thrust::t_facade,
    outcome: NonEmptyStr::new("В срезе есть работа начатая."),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Persistent;
);
