use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-code-to-doc",
    title: NonEmptyStr::new("Код ссылается на решение"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Маркер в коде называет решение строкой, которую сверяет скан реестра; несуществующее или заменённое решение — ошибка сборки реестра; where --file и refs показывают обратные ссылки."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
