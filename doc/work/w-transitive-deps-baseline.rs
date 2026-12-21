use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-transitive-deps-baseline",
    title: NonEmptyStr::new("Транзитивные зависимости: адаптер имя<TAB>источник из cargo metadata на шаг базы"),
    slice: crate::slice::s_1_2_0_components,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Адаптер даёт из cargo metadata строки имя:источник (смена источника — новая строка) для транзитивных зависимостей и подаёт их шагу базы (около 9 строк логики); новая транзитивная зависимость — отказ, исчезнувшая сокращает базу; база закоммичена"),
);
