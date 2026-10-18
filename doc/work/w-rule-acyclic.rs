use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-acyclic",
    title: NonEmptyStr::new("Замер Acyclic"),
    slice: crate::slice::s_workspace_graph,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("rule! с Acyclic { kinds } — граф членов по выбранным видам зависимостей ацикличен; const-утверждение скана; атака и контроль."),
);
