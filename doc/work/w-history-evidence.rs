use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-history-evidence",
    title: NonEmptyStr::new("Восстановление из истории судится"),
    slice: crate::slice::s_intake_followups,
    origin: WorkOrigin::Request(crate::intake::i_history_evidence),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Событие landed с evidence = history, записанное в новом коммите, калитка принимает только для работы, чьи коммиты уже в истории, и только через journal import; руками записанное — отказ; тест."),
);
