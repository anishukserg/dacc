use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-cli-hygiene",
    title: NonEmptyStr::new("Скрытые дефекты разбора и переносимости инструмента"),
    violated: NonEmptyStr::new(
        "Тема коммита проверяется в том виде, в каком её запишет git; коды выхода различают причины; значения аргументов не поглощаются как флаги; инструмент собирается вне Unix; JSON экранирован целиком; путь реестра не выходит из репозитория."
    );
    status: LimitationStatus::Resolved(crate::work::w_commit_cleanup)
);
