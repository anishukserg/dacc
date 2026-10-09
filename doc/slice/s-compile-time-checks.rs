use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-compile-time-checks",
    title: NonEmptyStr::new("Проверки на этапе компиляции: форма, поведение, переход"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Четыре решения до начала работ решения 56: ось «форма / поведение / переход» в шкале силы гарантий; вход rule! в продуктовые крейты процедурным макросом с общим кодом вердикта и калиткой-отчётом; граница прав калитки; внешнее погашение записи baseline. Исходные данные — doc/slice/s-compile-time-checks.md."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
