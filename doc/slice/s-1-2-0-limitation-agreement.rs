use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-limitation-agreement",
    title: NonEmptyStr::new("Выпуск 1.2: статус ограничения, прочитанный из текста, сверяется со значением компилятора"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Выпуск 1.2 (решение владельца D-004.8): скан порождает по каждой записи ограничения утверждение, что класс статуса, прочитанный из текста, совпадает со значением, которое видит компилятор (const fn dacc_work::limitation_status_class): тип-тень и любое иное расхождение — ошибка сборки с slug записи; разбор формы живёт в dacc-scan и один на скан и слой доступа; нечитаемые записи не утверждаются и называются как прежде; ограничение l-status-read-from-text снято."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
