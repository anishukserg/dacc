use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rules-protection",
    title: NonEmptyStr::new("Защита файлов правил качества: любая правка — ослабление с Dacc-Loosen и правом loosen"),
    slice: crate::slice::s_1_2_0_rules_protection,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Правка clippy.toml, .clippy.toml, deny.toml, rustqual.toml, .cargo/config.toml (бриф штаба 2026-12-15 о линтах) в любом каталоге и секций [workspace.lints*], [lints*] и точечных ключей lints в любом Cargo.toml без трейлера Dacc-Loosen отклоняется хуком коммита, с трейлером — проходит хук, а приземление без права loosen отказывает; ключи добавочных шагов калитки в dacc.toml (extra_steps, step_<имя>_*) и закреплённые версии — под тем же режимом: любая правка, включая добавление шага и ужесточение, — ручка (решение 82, «Первое» и «Четвёртое»), скрипты шагов, .config/nextest.toml (решение 84) и перечень границы имён doc/names-boundary.txt (перенесено из w-names-identifier-exception) защищаются включением в quality_files; правка [workspace.dependencies] свободна; база из quality_baselines, где одни удаления строк (мультимножество), проходит, добавленная строка — ручка; ключи quality_files (дополняет умолчание) и quality_baselines разбираются, сужение списка — ручка; слияние с правкой судится, корневой коммит не судится; запись upgrade u-1-2-0-quality-files описывает ключи; тесты tests/quality_files_loosening.rs и юнит-тесты protected_text и only_deletions зелёные"),
);
