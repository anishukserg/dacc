use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-l3-intake",
    title: NonEmptyStr::new("L3: входящий поток с TTL"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Запись intake! с видом, владельцем, сроком и исходом; происхождение Request; открытая заявка с истёкшим сроком — отказ калитки по дате коммита; продление срока — ослабление храповика."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
