use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-version-1-2-0",
    title: NonEmptyStr::new("Версия 1.2.0"),
    slice: crate::slice::s_release_1_2_0,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_030),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Версия рабочего пространства и точные зависимости крейтов DACC — 1.2.0, Cargo.lock обновлён; правила с версией ввода по-прежнему судят дерево (тест version/rule_tests.rs); semver-checks против 1.1.0 чист."),
);
