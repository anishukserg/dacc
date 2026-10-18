use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-banned-edges",
    title: NonEmptyStr::new("Замер BannedEdges"),
    slice: crate::slice::s_workspace_graph,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("rule! с BannedEdges { from, to, reason } — const-утверждение скана по снимку; новое разрешённое ребро — ручка; атака и контроль."),
);
