use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-remote-tests",
    title: NonEmptyStr::new("Выпуск 1.2: удалённый шаг тестов калитки — назначенная машина по локальной настройке клона"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Шаг тестов калитки идёт на назначенной машине по локальной настройке клона; дерево того же хеша, версии сверены, недоступная машина — локальный прогон со строкой (решение 85)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
