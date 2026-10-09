use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-survey-emit-flag",
    title: NonEmptyStr::new("survey объявляет --emit, но отвергает его"),
    violated: NonEmptyStr::new(
        "Команда принимает аргументы так, как объявляет её справка: survey --emit <путь> записывает отчёт в файл (RFC-0003)."
    ),
);
