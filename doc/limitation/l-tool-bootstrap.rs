use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-tool-bootstrap",
    title: NonEmptyStr::new("Строгий храповик макроса блокирует сборку инструмента DACC"),
    violated: NonEmptyStr::new(
        "Инструмент, которым порождаются проекции, собирается и тогда, когда проекции его собственных крейтов устарели: уменьшившийся файл с неспущенной записью долга не мешает выполнить cargo dacc emit rules (решение 60)."
    ),
);
