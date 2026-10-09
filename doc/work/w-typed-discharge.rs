use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-typed-discharge",
    title: NonEmptyStr::new("Типизированное погашение записи известного долга"),
    slice: crate::slice::s_external_debt,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_062),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Запись известного долга несёт погашение ByWork или ByDebt; ссылка на несуществующую работу или долг не компилируется; погашение брошенной работой или закрытым долгом — ошибка сборки; атака с кодом ошибки и позитивный контроль; шаг upgrade!."
    ),
);
