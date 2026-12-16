use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-lints-fix-libs-core",
    title: NonEmptyStr::new("Исправление мест линтов в базовых библиотечных крейтах"),
    slice: crate::slice::s_1_2_0_lints,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Пары крейт × линт до 30 мест в крейтах dacc-core, dacc-journal, dacc-work, dacc-rules и dacc-scan исправлены по замеру w-lints-standard, по крейту на коммит, без изменения поведения; clippy с правилами стандарта чист в этих крейтах, кроме LINT-DEBT; публичный API не изменился, semver-checks чистый"),
);
