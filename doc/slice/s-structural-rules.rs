use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-structural-rules",
    title: NonEmptyStr::new("Правило модели: норма и мера в одной записи"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Запись rule! несёт обязательную меру и baseline с типизированным погашением; скан вычисляет меру по продукту с кэшем по файлам и сверяет ратчетом; бюджет размера файла DACC перенесён из внутреннего теста в правило реестра."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
