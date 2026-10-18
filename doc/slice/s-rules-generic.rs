use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-rules-generic",
    title: NonEmptyStr::new("Обобщённые замеры правил"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "rule! выражает правило проекта параметрами: ForbiddenPattern, MarkerNear, RequiredAttr, PatternInventory и область scope с мерой в байтах; каждое — ошибка компиляции через check_crate!(), ослабление параметра — ручка храповика (решение 68)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
