use dacc_core::NonEmptyStr;

dacc_work::thrust!("t-borrow-from-pilot-a",
    title: NonEmptyStr::new("Заимствовать механизмы пилота A в DACC — типом, а не скриптом"),
    outcome: NonEmptyStr::new(
        "Каждый заимствованный у пилота A механизм выражен в DACC типом или compile-time-проверкой, а не runtime-скриптом поверх markdown; что нельзя выразить типом, не заимствуется. Кандидаты: наблюдаемые гарантии, ратчет миграции проверок, anti-vacuity, реестр ограничений, контрактные границы, критерии решений."
    ),
);
