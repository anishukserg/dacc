use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-directives-unchecked",
    title: NonEmptyStr::new("Свежесть файлов-директив не проверяется калиткой"),
    violated: NonEmptyStr::new(
        "Файлы-директивы агентов совпадают с порождёнными: калитка отказывает на устаревшем AGENTS.md."
    ),
);
