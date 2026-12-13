use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-changelog-1-1-0-gate-names",
    title: NonEmptyStr::new("CHANGELOG 1.1.0: шаг journal без зависания и страж внешних имён"),
    slice: crate::slice::s_1_1_0_release,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("запись в CHANGELOG 1.1.0 двух видимых изменений: зависание шага journal и страж внешних имён; код не меняется") },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Раздел Fixed версии 1.1.0 в CHANGELOG.md описывает исправление зависания шага journal при многих файлах событий и страж внешних имён: перечень границы, суд pre-push тем же кодом, что шаг гейта, и суд только новых коммитов."),
);
