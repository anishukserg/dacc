use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-gate-speed",
    title: NonEmptyStr::new("Скорость и честность калитки: тесты через nextest, свой каталог сборки у каждого дерева"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Шаг тестов калитки идёт через cargo nextest (решение 74), время шага измерено до и после, отказ шага показывает digest; рабочее дерево и дерево коммита собираются в разных каталогах; вызов инструмента в дереве не зависит от поведения, которое cargo обещает сделать ошибкой."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Crate,
);
