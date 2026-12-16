use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-gate-color",
    title: NonEmptyStr::new("Выпуск 1.2: калитка не зависит от цвета вывода в окружении"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "калитка задаёт CARGO_TERM_COLOR=never своим шагам и удалённому шагу тестов; с CARGO_TERM_COLOR=always в окружении вердикт тот же, что без него; тест, красный до правки, держит это."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
