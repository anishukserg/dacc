use dacc_core::NonEmptyStr;
use dacc_work::Rating;

dacc_work::third_party!("tp-quote",
    title: NonEmptyStr::new("Построение токенов Rust в скане: порождение кода по разобранной разметке"),
    package: NonEmptyStr::new("quote"),
    in_product: Rating::Yes,
    attack_surface: Rating::Indirect,
    security_function: Rating::No,
    rationale: NonEmptyStr::new("Собирает токены порождаемого скана кода из его собственных значений; текст не разбирает и внешний ввод не читает. Имена из файлов дерева попадают в порождённый код только после проверки идентификаторов скана. Защитных функций не выполняет."),
);
