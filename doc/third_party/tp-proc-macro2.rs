use dacc_core::NonEmptyStr;
use dacc_work::Rating;

dacc_work::third_party!("tp-proc-macro2",
    title: NonEmptyStr::new("Токены и их позиции в тексте Rust: разбор записей и разметки без компилятора"),
    package: NonEmptyStr::new("proc-macro2"),
    in_product: Rating::Yes,
    attack_surface: Rating::Yes,
    security_function: Rating::Indirect,
    rationale: NonEmptyStr::new("Лексер и тип токенов под syn: вне процедурного макроса разбирает исходный текст дерева своей запасной реализацией, поэтому поверхность та же, что у syn. Проверки скана, которые читают координаты в тексте (включена span-locations), опираются на его разбор; защитных функций пакет не выполняет."),
);
