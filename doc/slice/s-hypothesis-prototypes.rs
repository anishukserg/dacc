use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-hypothesis-prototypes",
    title: NonEmptyStr::new("Гипотезы получают прототипы и заведённые проверки"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Drift-индекс и выдача по допуску имеют прототипы с сценариями на самом DACC; вычисляемая ёмкость и ledger долга — заведённые исследования с критериями провала из решения 52; сама проверка остаётся за внешним пилотом."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
