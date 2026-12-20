use dacc_core::NonEmptyStr;
use dacc_work::Rating;

dacc_work::third_party!("tp-chrono",
    title: NonEmptyStr::new("Тип даты NaiveDate: поле decided_at записей реестра и значение макроса date!"),
    package: NonEmptyStr::new("chrono"),
    in_product: Rating::Yes,
    attack_surface: Rating::No,
    security_function: Rating::No,
    rationale: NonEmptyStr::new("Даёт тип `NaiveDate` полю `decided_at` схемы записей (dacc-knowledge) и значение макроса `date!`, который в крейте реестра зовёт `NaiveDate::from_ymd_opt` от трёх целых литералов; неверную дату отклоняет компиляция до вызова. Текст дат пакет не разбирает (`parse_from_str` в дереве нет), и журнал от него не зависит. Включён только `std`, без часов, часовых поясов и serde. Защитных функций не выполняет."),
);
