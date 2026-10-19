use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-cfg-test-stmt",
    title: NonEmptyStr::new("#[cfg(test)] на выражении-операторе не съедает следующий оператор"),
    slice: crate::slice::s_pilot_angarabase,
    origin: WorkOrigin::Defect {
        specification: crate::rfc::rfc_2026_002,
        violated: NonEmptyStr::new("Тестовый код — элемент под #[cfg(test)], и по тому же определению считаются production-строки; атрибут на выражении-операторе без ; (if, match, блок) лексер распространяет и на следующий оператор: FileLines недосчитывает, а правила production_only его не видят."),
    },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Атрибут #[cfg(test)] на выражении-операторе покрывает ровно этот оператор; следующий оператор — производственный код; тест на минимальном воспроизведении пилота (if без ;) и на match и блоке."),
);
