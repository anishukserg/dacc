use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-chrono-advisory-ignore",
    title: NonEmptyStr::new("RUSTSEC-2026-0543 (chrono unmaintained) — ignore с причиной и датой пересмотра"),
    slice: crate::slice::s_1_1_0_release,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("решение владельца 2026-12-13 по стандарту цепочки поставок портфеля (ignore у advisory — только с причиной и датой пересмотра): предупреждение без безопасной версии остановило полный ярус гейта, код продукта не меняется") },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("deny.toml игнорирует RUSTSEC-2026-0543 с причиной: chrono без сопровождения; NaiveDate в публичном API (схема dacc-knowledge, макрос date!), замена ломает API — перевод на тип даты dacc-core в 2.0; пересмотр 2027-03-01. Полный ярус гейта (cargo deny check) снова проходит, другие advisories судятся как прежде. Комментарий dev-зависимости chrono в crates/dacc-work/Cargo.toml говорит правду: NaiveDate в публичном API, потребитель реестра зависит от chrono сам."),
);
