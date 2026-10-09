use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-lock-takeover",
    title: NonEmptyStr::new("Атомарный захват протухшей блокировки"),
    slice: crate::slice::s_cli_hygiene,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_lock_takeover_race,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Протухшая блокировка снимается переименованием, и ровно один ожидающий её получает; держатель проверяется и без /proc; ожидание блокировки журнала не короче тайм-аута блокировки коммита; тест на двух ожидающих."
    ),
);
