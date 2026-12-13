use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-release-final",
    title: NonEmptyStr::new("Публикация 1.1.0: дата выпуска и итоговая проверка на коммите выпуска"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "раздел CHANGELOG 1.1.0 датирован днём публикации 2026-12-14; tools/release/check — все шаги ok на коммите выпуска при чистом дереве"
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
