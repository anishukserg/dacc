use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-journal-clock-order",
    title: NonEmptyStr::new("Порядок свёртки зависит от часов машин"),
    violated: NonEmptyStr::new(
        "Свёртка упорядочивает события по позиции в журнале, а не по времени: расхождение часов не меняет вердикт, и номер записи сравнивается как число (решение 57)."
    ),
);
