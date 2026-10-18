use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-gate-robustness",
    title: NonEmptyStr::new("Калитка детерминирована, проверенный коммит держится"),
    thrust: crate::thrust::t_honest_guarantees,
    outcome: NonEmptyStr::new(
        "Число атак калитки детерминировано (i-attack-count-flake), проверенный коммит, названный в reviewed, держится ссылкой и не собирается (i-review-snapshot-ref)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
