use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-record-id-unchecked",
    title: NonEmptyStr::new("Литерал идентификатора записи не сверяется с файлом"),
    violated: NonEmptyStr::new(
        "Идентификатор записи совпадает с именем её файла: расхождение — ошибка сборки, а поиск по ненайденному идентификатору отказывает, а не пропускает."
    );
    status: LimitationStatus::Resolved(crate::work::w_record_id_check)
);
