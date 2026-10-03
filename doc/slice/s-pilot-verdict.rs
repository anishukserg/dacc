use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-pilot-verdict",
    title: NonEmptyStr::new("Вердикт пилота зафиксирован исходом направления"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Реестр несёт запись чтения вердикта пилота: девять гипотез против критериев до старта, исход «продолжать» и открытые зазоры названы; направление закрывает свой исход вердиктом, а не мнением."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
