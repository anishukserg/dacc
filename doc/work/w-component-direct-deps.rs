use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-component-direct-deps",
    title: NonEmptyStr::new("Новая прямая зависимость без записи компонента — отказ гейта"),
    slice: crate::slice::s_1_2_0_components,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Прямая зависимость, для которой нет записи компонента, отклоняется гейтом (сейчас это тест crates/dacc-scan/tests/component_completeness.rs); тест: новая зависимость без записи — отказ, с записью — проходит"),
);
