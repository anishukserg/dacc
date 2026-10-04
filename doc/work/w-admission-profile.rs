use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-admission-profile",
    title: NonEmptyStr::new("Профиль исполнителя: идентичность и права"),
    slice: crate::slice::s_executor_admission,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_003),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Профиль исполнителя — отдельная запись с идентичностью (имя, род: человек или агент, модель) и тремя независимыми правами: авторство, приземление, необратимое исполнение; профиль не сводится к полю ответа."
    ),
);
