use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-tests-temp-leak",
    title: NonEmptyStr::new("Выпуск 1.2: каталоги сценариев тестов не копятся во временном каталоге системы"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "на успехе каталог сценария тестов удаляется, на панике остаётся для разбора до следующего запуска, который убирает остатки мёртвых процессов; интеграционные тесты кладут каталоги под каталог сборки; страж каталога — одна реализация на все крейты; код продукта не меняется."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
