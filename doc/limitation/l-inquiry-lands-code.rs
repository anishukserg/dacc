use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-inquiry-lands-code",
    title: NonEmptyStr::new("Исследование приземляет код"),
    violated: NonEmptyStr::new(
        "Работа Inquiry не добавляет код: коммит, все трайлеры которого называют исследования, меняет только реестр документов (инвариант i-investigation-no-code)."
    ),
);
