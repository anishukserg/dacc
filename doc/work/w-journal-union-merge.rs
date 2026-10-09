use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-journal-union-merge",
    title: NonEmptyStr::new("Слияние журнала драйвером dacc-journal"),
    slice: crate::slice::s_journal_concurrency,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_journal_merge_conflict,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "cargo dacc journal merge сливает журнал как версию первого родителя и дописанный суффикс второй, а при расходящейся базе оставляет конфликт; hooks install объявляет драйвер в .gitattributes и настройке клона; тест сливает две ветки с одинаковым временем событий в журнал, который читается и сохраняет префикс."
    ),
);
