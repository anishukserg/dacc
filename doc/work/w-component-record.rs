use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-component-record",
    title: NonEmptyStr::new("Запись component! и утверждение полноты"),
    slice: crate::slice::s_component_completeness,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_056),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Схема component! с полями крейта, подсистемы и владельца; скан порождает утверждение полноты — член без записи и запись без члена не собираются; атака compile_fail с кодом ошибки и позитивным контролем; DACC заводит component! для своих крейтов."
    ),
);
