use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-build-tooling",
    title: NonEmptyStr::new("Дешевле сборка и меньше каталог сборки"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "Сборка ускорена кэшем sccache; debuginfo зависимостей в dev-сборках снижен до номеров строк, отладочная информация вынесена в отдельные файлы; устаревшие артефакты target/ убираются cargo-sweep; настройка описана в CONTRIBUTING.md."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
