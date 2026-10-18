use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-lints-inherited",
    title: NonEmptyStr::new("Замер LintsInherited"),
    slice: crate::slice::s_workspace_graph,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("rule! с LintsInherited требует lints=workspace у каждого члена снимка; const-утверждение скана; атака и контроль."),
);
