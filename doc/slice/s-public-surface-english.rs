use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-public-surface-english",
    title: NonEmptyStr::new("Публичная поверхность — английский без жаргона: пять крейтов ядра"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Описания, README и crate-level документация крейтов dacc-core, dacc-journal, dacc-knowledge, dacc-derive и dacc-scan — на английском без внутреннего жаргона; команды и коды отказа не переименованы."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
