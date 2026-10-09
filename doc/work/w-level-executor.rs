use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-level-executor",
    title: NonEmptyStr::new("Уровень подсистемы с исполнителем"),
    slice: crate::slice::s_l3_levels,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_065),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Калитка сверяет каждую запись level! с требованиями уровня L1–L4 и отказывает на невыполненном; понижение уровня — ручка ослабления; conformance печатает требования с отметкой; тест на каждый уровень."
    ),
);
