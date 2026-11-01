use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-diag",
    title: NonEmptyStr::new("Калитка показывает digest вместо окна строк"),
    slice: crate::slice::s_agent_diag,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_071),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Шаги калитки, запускающие rustc, получают --message-format=json; отказ шага показывает digest ридера решения 71 — код, главный спан и заголовок (первая строка rendered) каждой различной ошибки, повторы счётчиком — вместо первых 40 строк с ошибками и 12 строк хвоста; корневая причина не вытесняется каскадом производных сообщений, а у корня без спана следом идут полный rendered его сообщения (ошибка линковки) и последние строки журнала вне JSON (паника build.rs, бинарник, убитый сигналом); шаги, чей журнал калитка считает или который не cargo (атаки, проба кодов, fmt, deny, команда проекта), остаются окном. Интеграция идёт после ридера (w-digest-reader), отдельного решения не требует: контракт digest задан решением 71."),
);
