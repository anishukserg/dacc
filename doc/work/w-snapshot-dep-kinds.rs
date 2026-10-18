use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-snapshot-dep-kinds",
    title: NonEmptyStr::new("Вид зависимости в снимке"),
    slice: crate::slice::s_workspace_graph,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_068),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("doc/workspace.tsv называет вид каждой зависимости (normal, build, dev); emit workspace и проверка свежести; шаг upgrade!; тест."),
);
