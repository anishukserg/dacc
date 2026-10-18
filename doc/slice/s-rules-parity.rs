use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-rules-parity",
    title: NonEmptyStr::new("Параметры прежних замеров для проектов"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Шаблоны тестовых путей и разрешённые номерные файлы-части — параметры правила; переход AngaraBase на прежние замеры не даёт ложных срабатываний (решение 68)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
