use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-landing-recheck",
    title: NonEmptyStr::new("Калитка перепроверяет права и независимость приземления"),
    slice: crate::slice::s_l4_hardening,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_066),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Шаг журнала калитки для каждого нового события landed сверяет право landing (и loosen для ослабления) исполнителя по rights_in_force и независимость проверки по радиусу — теми же функциями, что work land; журнал, дописанный руками мимо work land, отвергается; тест на ручную запись."),
);
