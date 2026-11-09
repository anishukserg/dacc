use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-form-not-trusted",
    title: NonEmptyStr::new("Разбор записей доверял форме текста"),
    violated: NonEmptyStr::new(
        "Чтение записи не опирается на форму: вложенный комментарий снимается целиком, строка разбирается с настоящими escape-последовательностями, и упоминание идентификатора в комментарии не связывает записи."
    );
    status: LimitationStatus::Resolved(crate::work::w_record_parsing_hardening)
);
