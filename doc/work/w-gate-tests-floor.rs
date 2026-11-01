use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-tests-floor",
    title: NonEmptyStr::new("Калитка называет число прошедших тестов и сверяет его с полом дерева"),
    slice: crate::slice::s_gate_speed,
    origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_2026_004, limitation: crate::limitation::l_cargo_config_substitutes },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Вердикт калитки называет число прошедших тестов, и калитка сверяет его с полом из настройки проверяемого дерева, как doctest_floor сверяет атаки: runner в .cargo/config.toml и тест с собственным main, молча отвечающий на --list, дают число ниже пола и отказ, поэтому тот же пол закрывает l-nextest-harness-silent. Пол не ловит дерево, что печатает итог своей программой с любым числом или снижает пол в своей настройке, и не закрывает псевдонимы fmt, clippy и deny; ограничение l-cargo-config-substitutes заменено этой названной границей или снято другим механизмом."),
);
