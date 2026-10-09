use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-external-debt",
    title: NonEmptyStr::new("Погашение долга — работа или долг продукта"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Записи известного долга погашаются типизированной ссылкой на работу DACC или на долг продукта из файла debt_ids; несуществующий долг не компилируется; закрытый долг продукта или брошенная работа как погашение — ошибка сборки."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
