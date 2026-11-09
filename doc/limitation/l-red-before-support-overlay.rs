use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-red-before-support-overlay",
    title: NonEmptyStr::new("RedBefore накладывает на родителя и починку тестовой опоры"),
    violated: NonEmptyStr::new(
        "Доказательство RedBefore исполняет тест на родителе без починки: на родителя накладываются тестовые файлы коммита, несущие тесты, и новые файлы, но не изменённые вспомогательные модули тестов, в которых может лежать сама починка."
    );
    status: LimitationStatus::Resolved(crate::work::w_red_before_support)
);
