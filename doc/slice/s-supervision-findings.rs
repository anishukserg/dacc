use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-supervision-findings",
    title: NonEmptyStr::new("Находки надзора: право приземления и точность drift-индекса"),
    thrust: crate::thrust::t_access_layer,
    outcome: NonEmptyStr::new(
        "Право приземления исполняется командой work land; drift-индекс не считает тестовые фикстуры за дрейф и показывает только реальные осиротевшие якоря."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);