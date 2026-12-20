use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-status-read-from-text",
    title: NonEmptyStr::new("Статус ограничения в слое доступа читается из текста записи"),
    violated: NonEmptyStr::new(
        "Слой доступа читает поле status текстом, а компилятор вычисляет его значение: тип-тень `mod LimitationStatus` в файле записи прячет принятое ограничение под словом live, и ни ls, ни status его не называют. Расхождение чтения и значения компилятора не проверяет никто."
    );
    status: LimitationStatus::Resolved(crate::work::w_limitation_status_agreement)
);
