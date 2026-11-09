use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-empty-enforcement",
    title: NonEmptyStr::new("Схема допускает пустые доказательства"),
    violated: NonEmptyStr::new(
        "Гарантия и инвариант, объявленные проверенными, называют хотя бы один тест; атака и контроль гарантии различны; NonEmptyStr отвергает строку из одних пробельных символов Unicode."
    );
    status: LimitationStatus::Resolved(crate::work::w_nonempty_enforcement)
);
