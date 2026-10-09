use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-commit-cleanup",
    title: NonEmptyStr::new("Тема, коды выхода и разбор аргументов"),
    slice: crate::slice::s_cli_hygiene,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_cli_hygiene,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "git commit получает --cleanup=strip, и строка-комментарий не становится темой; work различает «нечего коммитить» и отказ кодом выхода; флаги внутри значений аргументов не поглощаются; тест на каждый случай."
    ),
);
