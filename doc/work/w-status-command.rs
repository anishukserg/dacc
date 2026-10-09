use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-status-command",
    title: NonEmptyStr::new("Команда status — положение одним вызовом"),
    slice: crate::slice::s_agent_output,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_064),
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc status [--format json]: работы и захваты в полёте, устаревшие порождённые файлы, нарушения правил, срезы к закрытию, заявки у предела срока и следующая команда; ответ в пределах бюджета размера; тест на каждый раздел."
    ),
);
