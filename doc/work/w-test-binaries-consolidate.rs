use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-test-binaries-consolidate",
    title: NonEmptyStr::new("Интеграционные тесты dacc-cli сведены в несколько бинарей"),
    slice: crate::slice::s_1_2_0_test_review,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Интеграционные тесты dacc-cli сведены в 8 бинарей tests/<группа>/main.rs; отдельными остались 16 файлов: 13 тяжёлых из .config/nextest.toml, env_isolation, frozen_registry, publish_set. Тестовых бинарей dacc-cli было 211, стало 24, тестов по-прежнему 1905. Тесты, названные в red_before журнала, находятся в прежней форме <старый_файл>::<fn>. Обвязка внутри dacc-cli сведена: база тестов ослаблений, базы репозиториев work_support, хук commit-msg, rule_pattern_*, проверка RULES OK, WITH_CALL, разбор JSON. Копии вне dacc-cli (очистка окружения cargo в dacc-scan, dacc-derive и dacc-rules-macro, фикстура dacc-scan) общим модулем dacc-cli не сводятся и остаются: их берёт база дублей w-gate-dupes. Выполняется после ревью w-tests-redundancy-review: лишнее не сводится. В сдаче — время сборки тестов и одного мутанта до и после: сборка с нуля 1m20.9s → 33.2 s, перелинковка 7.4 s → 5.6 s, мутант version.rs:73 (сборка + тесты) 10.7 s + 121.9 s → 4.5 s + 93.0 s."),
);
