use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-capacity-rename-silent",
    title: NonEmptyStr::new("Переименование ключа настройки без шага миграции"),
    violated: NonEmptyStr::new(
        "Ломающее изменение контракта несёт шаг миграции: переименованный ключ dacc.toml отвергается с подсказкой нового имени, а upgrade! и CHANGELOG называют замену."
    ),
);
