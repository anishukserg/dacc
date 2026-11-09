use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-shared-test-env",
    title: NonEmptyStr::new("Тесты делят окружение процесса"),
    violated: NonEmptyStr::new(
        "Тесты инструмента независимы: окружение передаётся дочернему процессу, а не процессу тестов; глобальная настройка git изолирована; проверка неизменности файла не зависит от точности времени файловой системы."
    );
    status: LimitationStatus::Resolved(crate::work::w_test_isolation)
);
