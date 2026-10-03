use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-public-surface-github-english",
    title: NonEmptyStr::new("Публичная поверхность GitHub — английский без жаргона"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Корневой README, CONTRIBUTING, SECURITY, DACC.md и GUARANTEES.md — на английском без внутреннего жаргона; команды и коды отказа не переименованы; реестр doc/ остаётся русским."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
