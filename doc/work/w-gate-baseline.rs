use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-baseline",
    title: NonEmptyStr::new("Шаг базы: строки ключ<TAB>описание против закоммиченной базы, база только сокращается"),
    slice: crate::slice::s_1_2_0_gate_steps,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Шаг базы читает строки ключ<TAB>описание и сверяет их с закоммиченной базой: новая строка — отказ, исчезнувшая удаляется тем же коммитом и только при полном прогоне, частичный прогон только отказывает на новых; тесты: новая, исчезнувшая, полный и частичный прогон"),
);
