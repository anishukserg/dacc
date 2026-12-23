use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-loosening-knob-since",
    title: NonEmptyStr::new("Ручки ослабления 1.2 не судят историю задним числом"),
    slice: crate::slice::s_1_2_0_knob_since,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Правило ослабления не судит историю задним числом: коммит, сделанный до ручки, ею не судится (loosening.rs, version.rs)") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Ручки ослабления, введённые в 1.2.0, не судят коммит диапазона, чьё дерево закрепляет dacc-work ниже 1.2.0, на всех путях суда истории; ручки 1.0 и 1.1 судят как прежде, коммит, который создаётся, судится без условий; тест красный на родителе."),
);
