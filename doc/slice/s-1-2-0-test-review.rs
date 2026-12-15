use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-test-review",
    title: NonEmptyStr::new("Выпуск 1.2: ревью и сведение тестов — избыточные и пересекающиеся тесты убраны с доказательством, интеграционные тесты dacc-cli сведены в несколько бинарей"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Избыточные и пересекающиеся тесты по описи удалены или слиты только с названием теста, который держит то же обещание, тесты из red_before журнала не тронуты; интеграционные тесты dacc-cli сведены в несколько бинарей, тесты из red_before остаются находимыми (решение 84, «Пятое» и «Шестое»)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
