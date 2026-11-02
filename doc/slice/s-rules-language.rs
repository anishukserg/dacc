use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-rules-language",
    title: NonEmptyStr::new("Язык шаблонов и члены по шаблону"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Шаблон правила знает альтернативы, строковые литералы и ограниченный разрыв, члены охвата задаются шаблоном имени (решение 70); layering AngaraBase — одно правило вместо 29; гейты direct_env_guard, dialect_governance, tde_no_swallow_guard и test_assert_quality переносятся без скриптов, а в pg_leak_deny проверка pg_catalog. внутри строки остаётся скриптом: атома «содержит» в языке нет."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
