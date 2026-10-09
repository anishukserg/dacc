use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-intake-ttl",
    title: NonEmptyStr::new("Срок заявки исполняет калитка"),
    slice: crate::slice::s_l3_intake,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_065),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Шаг калитки отказывает на открытой заявке с истёкшим сроком по дате проверяемого коммита; продление срока — ручка ослабления храповика; status показывает заявки у предела; тесты на истечение и продление."
    ),
);
