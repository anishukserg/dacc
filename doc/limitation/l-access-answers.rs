use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-access-answers",
    title: NonEmptyStr::new("Ответы инструмента утверждали больше, чем проверено"),
    violated: NonEmptyStr::new(
        "Ответ утверждает только проверенное и называет усечение явно (RFC-0003): счётчик ведёт каждую стадию, ошибка аргумента называет аргумент, поле truncated соответствует усечению, разметка читается из кода, а не из комментария, и метрика считает коммиты, а не строки трейлеров."
    );
    status: LimitationStatus::Resolved(crate::work::w_access_answers)
);
