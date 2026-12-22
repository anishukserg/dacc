use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-build-dir-sweep",
    title: NonEmptyStr::new("Выпуск 1.2: чистка каталогов сборки по журналу использования"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "каталоги сборки проекта чистятся dacc по журналу использования; по умолчанию выключено."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
