use dacc::{BlastRadius, NonEmptyStr};

dacc::slice!("s-facade-done",
    title: NonEmptyStr::new("Закрытый срез образца фасада"),
    thrust: crate::thrust::t_facade,
    outcome: NonEmptyStr::new("Все работы среза приземлены."),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate;
);
