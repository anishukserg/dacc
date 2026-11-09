use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-red-before-name",
    title: NonEmptyStr::new("RedBefore называл функцию, а не тест"),
    violated: NonEmptyStr::new(
        "RedBefore доказывает тест: имя точно совпадает с именем функции, и на ней стоит атрибут теста — префикс имени и обычная функция не принимаются"
    );
    status: LimitationStatus::Resolved(crate::work::w_red_before_test)
);
