use dacc_core::NonEmptyStr;
use dacc_work::Rating;

dacc_work::third_party!("tp-quote",
    title: NonEmptyStr::new("Обратная запись узлов syn в токены: текст отказов скана правил и начало тела якоря"),
    package: NonEmptyStr::new("quote"),
    in_product: Rating::Yes,
    attack_surface: Rating::Indirect,
    security_function: Rating::No,
    rationale: NonEmptyStr::new("Скан берёт из пакета только `quote::ToTokens`: `quote!` не вызывается и кода пакет не порождает. Узел, который syn разобрал из файла дерева, превращается обратно в токены: выражение записи правила — в текст отказа скана (rules.rs, `tokens`), узел якоря — в токен, с которого считается начало тела якоря (anchors.rs, `body_start_line`; строка идёт в `line_start` и `source_text` якоря). Текста пакет не читает: на входе узлы syn, поэтому поверхность косвенная, через syn. Защитных проверок на нём нет: результат — текст сообщения и номер строки."),
);
