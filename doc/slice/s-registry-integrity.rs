use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-registry-integrity",
    title: NonEmptyStr::new("Скан реестра не пропускает молча"),
    thrust: crate::thrust::t_honest_guarantees,
    outcome: NonEmptyStr::new(
        "Каждое порождённое утверждение исполняется; идентификатор записи совпадает с файлом; ссылку создаёт только скан; схема не допускает пустых доказательств."
    ),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate,
);
