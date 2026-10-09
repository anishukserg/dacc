use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-empty-enforcement",
    title: NonEmptyStr::new("Схема допускает пустые доказательства"),
    violated: NonEmptyStr::new(
        "Гарантия и инвариант, объявленные проверенными, называют хотя бы один тест; атака и контроль гарантии различны; NonEmptyStr отвергает строку из одних пробельных символов Unicode."
    ),
);
