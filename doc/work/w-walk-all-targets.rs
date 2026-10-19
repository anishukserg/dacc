use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-walk-all-targets",
    title: NonEmptyStr::new("Правило видит benches/, examples/ и build.rs"),
    slice: crate::slice::s_pilot_angarabase,
    origin: WorkOrigin::Defect {
        specification: crate::rfc::rfc_2026_002,
        violated: NonEmptyStr::new("Область правила — шаблоны путей от корня члена (решение 68), и правило действует во всём члене; файлы benches/, examples/ и build.rs члена не видит ни одно правило, и запрещённое в них проходит."),
    },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("check_crate и калитка обходят, кроме каталога корня и tests/, каталоги benches/ и examples/ и файл build.rs члена; классификация тестов и область применяются к ним как к прочим файлам; тест: запрещённый шаблон в каждом из трёх мест — нарушение."),
);
