use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-public-surface-tool-english",
    title: NonEmptyStr::new("Публичная поверхность — английский без жаргона: слой L2, инструмент, фасад и changelog"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Описания, README и crate-level документация крейтов dacc-work, dacc-access, dacc-cli, dacc и CHANGELOG.md — на английском без внутреннего жаргона; команды и коды отказа не переименованы."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
