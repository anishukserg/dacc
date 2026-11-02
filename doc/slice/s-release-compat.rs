use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-release-compat",
    title: NonEmptyStr::new("Выпуск DACC не заставляет проект править свои файлы"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "Записи в форме 1.1 собираются каждым выпуском 1.x, реестр подключается одной строкой и одним фасадом, инструмент новее дерева работает в пределах major, а cargo dacc upgrade называет только то, что требует действия."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
