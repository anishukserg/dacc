use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-l4-metrics",
    title: NonEmptyStr::new("L4: метрики потока"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "metrics считает коммиты на работу, долю служебных, время цикла от захвата до приземления, нагрузку на проверку, динамику долга и возраст заявок, в тексте и JSON."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
