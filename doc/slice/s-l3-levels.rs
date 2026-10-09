use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-l3-levels",
    title: NonEmptyStr::new("L3: ёмкость долга и уровни с исполнителем"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "debt_capacity ограничивает записи известного долга; объявленный уровень подсистемы сверяется с требованиями, понижение — ослабление храповика; conformance печатает требования с отметкой выполнения."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
