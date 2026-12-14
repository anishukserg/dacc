use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-component-columns",
    title: NonEmptyStr::new("Колонки стандарта в записях компонентов"),
    slice: crate::slice::s_1_2_0_components,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Записи doc/component/c-*.rs несут колонки стандарта: в продукте, поверхность атаки, функции безопасности, обоснование; записи для chrono, syn, quote и proc-macro2 заведены; проверка полноты проходит"),
);
