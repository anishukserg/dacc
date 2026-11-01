use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-tests-floor",
    title: NonEmptyStr::new("Калитка называет число прошедших тестов и сверяет его с полом дерева"),
    slice: crate::slice::s_gate_speed,
    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_2026_004, limitation: crate::limitation::l_cargo_config_substitutes },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Вердикт калитки называет число прошедших тестов, и калитка сверяет его с полом из настройки проверяемого дерева, как doctest_floor сверяет атаки: подмена запуска тестов псевдонимом или runner в .cargo/config.toml, тест с собственным main, молча отвечающий на --list, и дерево, что печатает итог своей программой, дают число ниже пола и отказ; тот же пол закрывает l-nextest-harness-silent; ограничение l-cargo-config-substitutes снято или заменено названной границей."),
);
