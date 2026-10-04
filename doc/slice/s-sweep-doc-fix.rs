use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-sweep-doc-fix",
    title: NonEmptyStr::new("Верная семантика cargo-sweep в CONTRIBUTING.md"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "CONTRIBUTING.md не утверждает, что cargo sweep --time 0 опустошает target/: флаг --time N удаляет только артефакты старше N дней, а полное опустошение — cargo clean."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
