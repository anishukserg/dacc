use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-limitation-accepted",
    title: NonEmptyStr::new("Ограничение можно принять с причиной"),
    slice: crate::slice::s_ceremony_friction,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_077),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("limitation! с причиной не требует работы Divergence и не держит срез; причина вместе с работой — отказ при сборке; cargo dacc status называет число принятых ограничений, а ls limitation — причину. Запись без причины ведёт себя как раньше."),
);
