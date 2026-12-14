use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-components",
    title: NonEmptyStr::new("Выпуск 1.2: записи сторонних компонентов по стандарту, прямая зависимость без записи — отказ, транзитивные — база"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Записи компонентов несут колонки стандарта (в продукте, поверхность атаки, функции безопасности, обоснование), записи есть для chrono, syn, quote и proc-macro2; новая прямая зависимость без записи отклоняется гейтом; транзитивные зависимости идут через шаг базы (решение 82)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
