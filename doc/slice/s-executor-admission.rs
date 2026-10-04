use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-executor-admission",
    title: NonEmptyStr::new("Допуск исполнителя: профиль, права, радиус места"),
    thrust: crate::thrust::t_access_layer,
    outcome: NonEmptyStr::new(
        "Профиль исполнителя несёт идентичность и права, where сопоставляет их с радиусом места и отвечает допуском; после этого RFC-0003 поднимается из Draft в Active."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
