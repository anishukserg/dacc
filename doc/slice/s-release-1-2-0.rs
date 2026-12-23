use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-release-1-2-0",
    title: NonEmptyStr::new("Выпуск 1.2.0: единый контроль качества Rust-проектов"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Версия рабочего пространства — 1.2.0, крейты DACC зависят друг от друга точной версией; semver-checks против 1.1.0 чист; CHANGELOG называет 1.2.0 с датой; tools/release/check — OK на коммите выпуска при чистом дереве; тег v1.2.0 стоит на коммите выпуска, публикацию и push делает сопровождающий."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
