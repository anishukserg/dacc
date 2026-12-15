use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-test-binaries-consolidate",
    title: NonEmptyStr::new("Интеграционные тесты dacc-cli сведены в несколько бинарей"),
    slice: crate::slice::s_1_2_0_test_review,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Интеграционные тесты dacc-cli сведены в несколько бинарей. Тесты, названные в red_before журнала, остаются находимыми. Выполняется после ревью w-tests-redundancy-review: лишнее не сводится. Общая обвязка тестов сведена в модули поддержки по семействам разбора find-dup-defs (/home/dev/claude-tmp/dacc-agent/1.2/fdd-review.md, раздел 4: очистка окружения cargo, фикстура dacc-scan, базовые репозитории реестра, база тестов ослаблений и другие). В сдаче — время сборки тестов и время одного мутанта dacc-cli до и после."),
);
