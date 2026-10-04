use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-drift",
    title: NonEmptyStr::new("drift: где документация расходится с кодом"),
    slice: crate::slice::s_access_goal,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "drift отвечает из реестра: размеченные якоря кода без ссылающихся документов и отменённые решения, чей код не убран; без расхождений — отдельный ответ."
    ),
);
