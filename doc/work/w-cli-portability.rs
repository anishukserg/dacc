use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-cli-portability",
    title: NonEmptyStr::new("Переносимость и экранирование инструмента"),
    slice: crate::slice::s_cli_hygiene,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_cli_hygiene,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Unix-специфичный код хуков под cfg(unix), и крейт собирается для Windows; поле specification экранируется в JSON; путь реестра в dacc.toml — относительный и внутри репозитория; нулевой хеш распознаётся для SHA-256; тест на каждый случай."
    ),
);
