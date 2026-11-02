use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-project-start",
    title: NonEmptyStr::new("Старт проекта одной командой"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "Проект на Rust без реестра начинает вести работу по DACC одной командой: реестр собирается, калитка зелёная, первая работа приземляется напечатанной командой, и заглушки каталогов не нужны."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
