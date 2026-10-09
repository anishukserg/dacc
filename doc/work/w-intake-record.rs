use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-intake-record",
    title: NonEmptyStr::new("Запись intake! и происхождение Request"),
    slice: crate::slice::s_l3_intake,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_065),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Схема intake! с видом, источником, владельцем, датами и исходом, необязательным текстом через include_str!; скан порождает IntakeRef; WorkOrigin::Request(IntakeRef); исход «стала работой» сверяется с работой; атака и контроль."
    ),
);
