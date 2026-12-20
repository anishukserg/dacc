use dacc_core::NonEmptyStr;
use dacc_work::Rating;

dacc_work::third_party!("tp-chrono",
    title: NonEmptyStr::new("Календарные даты и время: макрос date!, даты записей реестра, метки времени журнала"),
    package: NonEmptyStr::new("chrono"),
    in_product: Rating::Yes,
    attack_surface: Rating::Indirect,
    security_function: Rating::No,
    rationale: NonEmptyStr::new("Разбирает и сравнивает календарные даты записей реестра и меток журнала: тексты берутся из файлов дерева проекта, а не из внешнего ввода; включены только std-возможности без часов, часовых поясов и serde. Ничего из защитного поручено не ему: даты порядка, а не доверия."),
);
