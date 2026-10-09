use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-one-commit-work",
    title: NonEmptyStr::new("Работа приземляется одним коммитом"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "work done приземляет работу одним коммитом с событиями журнала и закрытием среза; порождённые файлы перепорождаются сами; дефект чинится без отдельной записи ограничения; исполнитель задан один раз; число коммитов на работу измерено до и после."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
