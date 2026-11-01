use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-toolchain-1-99-1",
    title: NonEmptyStr::new("Тулчейн и минимальная версия 1.99.1"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "rust-toolchain.toml закрепляет 1.99.1, rust-version — 1.99.1; проект-проба тестов полного яруса объявляет 1.99.1, и ни один тест dacc-cli не требует тулчейна 1.83.0; калитка полного яруса проходит на 1.99.1 с тем же числом атак; шаг upgrade! и DACC.md называют новое требование."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
