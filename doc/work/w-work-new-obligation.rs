use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-work-new-obligation",
    title: NonEmptyStr::new("work new выражает происхождение Obligation"),
    slice: crate::slice::s_pilot_observations,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_035),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "work new принимает --origin obligation --obligation <o-slug> и генерирует запись с WorkOrigin::Obligation; отказ без --obligation называет, чего не хватает; рендер и разбор покрыты тестами."
    ),
);
