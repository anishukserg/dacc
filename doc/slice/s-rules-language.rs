use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-rules-language",
    title: NonEmptyStr::new("Язык шаблонов и члены по шаблону"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Шаблон правила знает альтернативы, строковые литералы и ограниченный разрыв, члены охвата задаются шаблоном имени (решение 70); layering AngaraBase — одно правило вместо 29, и пять гейтов класса B переносятся без скриптов."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
