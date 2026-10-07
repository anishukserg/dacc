use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-drift-counts-test-fixtures",
    title: NonEmptyStr::new("Drift-индекс считает якоря-фикстуры тестов за дрейф"),
    violated: NonEmptyStr::new(
        "Сбор якорей drift-индекса — наивный текстовый поиск doc_anchor(id=…), который ловит строковые фикстуры #[cfg(test)]-модулей как реальные якоря: 6 из 8 осиротевших — тесты скана, а не дрейф кода."
    ),
);