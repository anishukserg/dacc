use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-registry-bypass",
    title: NonEmptyStr::new("Обход конструктора ссылки вне файла записи"),
    violated: NonEmptyStr::new(
        "Ссылку на документ создаёт только скан: ни файл записи, ни другой модуль реестрового крейта не вызывает скрытый конструктор, и файлы записей не подключают код через include! или #[path]."
    );
    status: LimitationStatus::Resolved(crate::work::w_registry_bypass)
);
