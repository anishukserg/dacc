use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-review-links",
    title: NonEmptyStr::new("review! со ссылкой на работу, проверяющим и находками"),
    slice: crate::slice::s_l4_independence,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_066),
    taxon: taxon!(Subsystem, Knowledge),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "review! получает work, reviewer (профиль допуска) и находки с состоянием открыта или решена; скан связывает проверку с работой; шаг upgrade!; атака и контроль."
    ),
);
