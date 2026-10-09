use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-flow-metrics",
    title: NonEmptyStr::new("Метрики потока и время захвата"),
    slice: crate::slice::s_l4_metrics,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_066),
    taxon: taxon!(Subsystem, Access),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "work next пишет время в запись захвата; metrics считает коммиты на работу, долю служебных коммитов, время цикла, захваты против ёмкости, динамику записей известного долга и возраст заявок; машинный формат; тест на фикстуре журнала."
    ),
);
