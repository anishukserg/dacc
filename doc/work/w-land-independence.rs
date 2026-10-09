use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-land-independence",
    title: NonEmptyStr::new("Приземление требует независимой проверки по радиусу"),
    slice: crate::slice::s_l4_independence,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_066),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "work land для радиуса с требуемой независимостью выше «не автор» требует review! работы с проверяющим, удовлетворяющим требованию относительно автора и приземляющего; открытая находка — отказ; тесты на каждый вид независимости."
    ),
);
