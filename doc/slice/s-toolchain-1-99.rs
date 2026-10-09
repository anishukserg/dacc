use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-toolchain-1-99",
    title: NonEmptyStr::new("Тулчейн и минимальная версия 1.99"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "rust-toolchain.toml закрепляет 1.99.0, rust-version — 1.99; калитка полного яруса проходит на 1.99.0 с тем же числом атак; шаг upgrade! и DACC.md называют новое требование."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
