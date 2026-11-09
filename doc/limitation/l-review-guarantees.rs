use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-review-guarantees",
    title: NonEmptyStr::new("Ревью: честные гарантии дат и обязательств, дефекты инструмента"),
    violated: NonEmptyStr::new(
        "Объявлено «несуществующая дата — ошибка компиляции» и «молчаливое забывание обязательства невыразимо», но журнал принимал 31 февраля, а погашение обязательств не было подключено к сборке; work new писал замер мимо настроенного корня и оставлял файл при отказе."
    );
    status: LimitationStatus::Resolved(crate::work::w_review_guarantees)
);
