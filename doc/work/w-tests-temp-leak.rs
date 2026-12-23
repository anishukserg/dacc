use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-tests-temp-leak",
    title: NonEmptyStr::new("Каталоги сценариев тестов — один страж с уборкой, под каталогом сборки"),
    slice: crate::slice::s_1_2_0_tests_temp_leak,
    origin: WorkOrigin::Request(crate::intake::i_tests_temp_leak),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Один страж каталога сценария в dacc-core за признаком test-helpers (dev-зависимость dacc-cli, dacc-scan, dacc-rules, dacc; прежние стражи TempRepo, Fixture, Tree и TestTree переходят на него): на успехе каталог удаляется, на панике остаётся для разбора, при создании каталога dacc-<имя>-* убираются каталоги того же имени от мёртвых pid (Linux: /proc/<pid>, иначе пропуск). Интеграционные тесты кладут каталоги под CARGO_TARGET_TMPDIR, кроме тех, кому нужен путь вне рабочего пространства; юнит-тесты — temp_dir() со стражем. Код продукта не меняется."),
);
