use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-merge-loosening",
    title: NonEmptyStr::new("Слияние судится по каждой ручке ослабления храповика"),
    slice: crate::slice::s_1_1_0_landing_commits,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Каждая ручка ослабления храповика (перечень в loosening.rs) требует трейлера Dacc-Loosen и приземления держателем права loosen, и слияние не исключение; слияние, чья правка при разрешении добавила строку dacc.allow, не получает ни трейлера, ни проверки права: msg-check --range принимает его, work land --commit слияния профилем без loosen завершается успехом, пересмотр журнала от основы проходит, а обычный коммит с той же строкой отказан.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Слияние судится по каждой ручке ослабления, которую оно вносит против каждого из родителей (правило introduced, обобщённое с выдач прав на все ручки), в commit-msg, msg-check --range, приземлении (work land --commit слияния и коммиты работы при приземлении без путей) и пересмотре журнала; слияние, которое лишь наследует ручку одной стороны или объединяет ручки сторон, ничего не вносит. Тесты: слияние с добавленной строкой dacc.allow без Dacc-Loosen отказано диапазонной проверкой, профилем без loosen не приземляется, держателем loosen приземляется; контроль: обычный коммит с той же строкой отказан."),
);
