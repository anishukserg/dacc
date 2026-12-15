use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-lints-standard",
    title: NonEmptyStr::new("Линты по стандарту портфеля: clippy.toml и workspace.lints, LINT-DEBT с храповиком"),
    slice: crate::slice::s_1_2_0_lints,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("По брифу штаба 2026-12-15 о линтах: один прогон clippy с уровнями стандарта harness/rust-lints.md и clippy::cargo (warn) дал таблицу крейт × линт и время прогона; [workspace.lints.clippy] и clippy.toml следуют стандарту; все настоящие #[allow( и #![allow( переведены в #[expect(…, reason = …)], кроме названных в CHANGELOG с причиной, где expect невыполним (внутренние allow общих модулей тестов, allow в экспортируемых макросах), включены allow_attributes и allow_attributes_without_reason; пары крейт × линт больше 30 мест записаны корневым #![expect(clippy::<линт>, reason = \"LINT-DEBT: <N> мест на <дата>\")] генератором по образцу rc2-gen; включённый линт постоянной причиной не снимается (кроме panic_in_result_fn в тестах с Result); храповик — число строк LINT-DEBT и внутренних #![expect(, #![allow( и #![cfg_attr( не растёт, считается git grep -c без своего разбора Rust, рост — ручка ослабления; коммит правил ревьюит владелец; в сдаче — таблица, число LINT-DEBT и корневых expect, время clippy"),
);
