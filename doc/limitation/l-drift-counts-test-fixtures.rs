use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-drift-counts-test-fixtures",
    title: NonEmptyStr::new("Drift-индекс считает якоря-фикстуры тестов за дрейф"),
    violated: NonEmptyStr::new(
        "Сбор якорей drift-индекса — наивный текстовый поиск doc_anchor(id=…), который ловит строковые фикстуры #[cfg(test)]-модулей как реальные якоря: 6 из 8 осиротевших — тесты скана, а не дрейф кода."
    );
    status: LimitationStatus::Resolved(crate::work::w_drift_scan_precision)
);