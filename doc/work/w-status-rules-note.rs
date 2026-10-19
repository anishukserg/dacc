use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-status-rules-note",
    title: NonEmptyStr::new("status не пишет ok рядом с нарушениями правил"),
    slice: crate::slice::s_pilot_angarabase,
    origin: WorkOrigin::Defect {
        specification: crate::rfc::rfc_2026_003,
        violated: NonEmptyStr::new("Ответ слоя доступа не утверждает того, чего нет: при нарушениях правил status пишет в строке rules и в поле note JSON «ok (N members checked)» рядом с violations больше нуля."),
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Строка rules и note JSON у status называют число нарушений и членов с нарушениями, когда они есть, и «ok» — только без нарушений; тест на члене с нарушением."),
);
