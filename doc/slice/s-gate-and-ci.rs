use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-gate-and-ci",
    title: NonEmptyStr::new("Калитка и CI проверяют всё, что обещано"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Калитка проверяет свежесть файлов-директив; переименование ключа настройки несёт шаг миграции; CI проверяет изменение независимо от его калитки, а информационные задания не глушат сбои."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
