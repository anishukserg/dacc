use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-l4-hardening",
    title: NonEmptyStr::new("Независимость проверки не обходится"),
    thrust: crate::thrust::t_honest_guarantees,
    outcome: NonEmptyStr::new(
        "Проверка привязана к дереву, которое проверено, и калитка сама перепроверяет права и независимость каждого нового приземления — журнал, дописанный руками, не обходит ни то, ни другое."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
