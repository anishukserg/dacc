use dacc_core::NonEmptyStr;
use dacc_work::Rating;

dacc_work::third_party!("tp-syn",
    title: NonEmptyStr::new("Разбор Rust-кода: записи реестра, разметка #[doc_anchor] и вызовы макросов при скане"),
    package: NonEmptyStr::new("syn"),
    in_product: Rating::Yes,
    attack_surface: Rating::Yes,
    security_function: Rating::Indirect,
    rationale: NonEmptyStr::new("Разбирает исходный текст записей реестра и модулей продукта в build.rs потребителя: любой файл дерева проходит через его разбор, поэтому это главная поверхность ввода скана. Проверки скана (разметка якорей, обход реестра, меры правил) опираются на то, что разбор совпадает с разбором компилятора; сам пакет защитных функций не выполняет."),
);
