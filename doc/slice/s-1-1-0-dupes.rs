use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-dupes",
    title: NonEmptyStr::new("Публикация 1.1.0: текстовые копии функций вне тестов убраны до выпуска"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Шесть текстовых копий функций в коде (имена статуса и состояния работы, проверка хеша, поиск вызова макроса, замыкание with_index, map_err в freshness) и вторая обёртка JSON убраны; cargo dupes вне тестов находит только is_finished (WorkState и Stage), которую оставляет решение дирижёра; три новых публичных метода и функция названы в Upgrade notes."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
