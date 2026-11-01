use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-budgets",
    title: NonEmptyStr::new("Потолки в байтах для show, refs, find, brief, where и digest"),
    slice: crate::slice::s_access_budgets,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_073),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Ответы show, refs, find, brief, where и digest получают потолок в байтах для текста и для JSON: усечение структурное, с полями shown, total и truncated, JSON остаётся разбираемым, ответ называет, как получить остальное; тест проверяет правдивость счётчиков на каждой команде; запись invariant! держит потолок анкерами кода и теста."),
);
