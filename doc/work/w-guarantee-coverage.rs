use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-guarantee-coverage",
    title: NonEmptyStr::new("Реестр гарантий: обещание, атака, контроль"),
    slice: crate::slice::s_guarantee_coverage,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_041),
    taxon: taxon!(Subsystem, Knowledge),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Тип guarantee! и каталог guarantee/ построены по решению 41: запись несёт обещание, атакующий compile_fail-тест и позитивный контроль ссылками-константами, висящая ссылка не компилируется; обещания GUARANTEES.md силы «невозможно»/«компилятор» занесены реестром, пробелы названы."
    ),
);
