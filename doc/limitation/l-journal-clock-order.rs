use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-journal-clock-order",
    title: NonEmptyStr::new("Порядок свёртки зависит от часов машин"),
    violated: NonEmptyStr::new(
        "Свёртка упорядочивает события по позиции в журнале, а не по времени: расхождение часов не меняет вердикт, и номер записи сравнивается как число (решение 57)."
    );
    status: LimitationStatus::Resolved(crate::work::w_journal_position_order)
);
