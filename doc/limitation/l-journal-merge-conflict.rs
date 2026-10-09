use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-journal-merge-conflict",
    title: NonEmptyStr::new("Параллельные дописывания журнала конфликтуют при слиянии"),
    violated: NonEmptyStr::new(
        "Две ветки, каждая из которых дописала журнал, сливаются без ручного разрешения, и прежняя версия первого родителя остаётся префиксом (решение 57)."
    ),
);
