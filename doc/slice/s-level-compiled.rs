use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-level-compiled",
    title: NonEmptyStr::new("Записи уровня — скомпилированные записи реестра"),
    thrust: crate::thrust::t_compiled_registry,
    outcome: NonEmptyStr::new(
        "Объявления уровня doc/level/ входят в скомпилированный реестр планом скана plan::scan_plan, а не читаются текстом: имя файла сверяется с идентификатором, на каждую запись порождается константа-ссылка."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
