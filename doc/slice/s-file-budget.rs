use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-file-budget",
    title: NonEmptyStr::new("Долг размера файлов DACC погашен"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Каждый файл исходников DACC в бюджете правила r-file-size; записи известного долга правила удалены, и dacc.allow членов пусты."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
