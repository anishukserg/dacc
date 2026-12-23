use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-cargo-config-substitutes",
    title: NonEmptyStr::new("Настройка cargo проверяемого дерева подменяет запуск шагов калитки"),
    violated: NonEmptyStr::new(
        "Вердикт шага — вердикт того, что шаг запустил (решения 4 и 74), а .cargo/config.toml проверяемого дерева перекрывает запуск: псевдоним внешней подкоманды (nextest, а также fmt, clippy и deny; встроенные test и check псевдоним не перекрывает) заменяет её другой командой с кодом выхода 0, и шаг зелёный на дереве, на котором он отказывает (проба 2026-11-02: GATE OK при падающем тесте, неотформатированном коде, лишнем return и лицензии GPL); `[target.'cfg(all())'] runner = \"true\"` даёт зелёный шаг тестов с 0 тестов и у cargo nextest run, и у прежнего cargo test. Калитка требует от шага тестов свидетельство прогона — строку итога nextest в журнале, — и она ловит случайную подмену псевдонимом nextest, но не дерево, которое печатает итог своей программой, и не другие шаги."
    );
    status: LimitationStatus::Resolved(crate::work::w_gate_tests_floor)
);
