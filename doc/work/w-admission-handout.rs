use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-admission-handout",
    title: NonEmptyStr::new("Выдача работы сверяется с допуском профиля"),
    slice: crate::slice::s_hypothesis_prototypes,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_052),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc work next сверяет радиус выдаваемой работы с правами профиля DACC_EXECUTOR и отказывает кодом admission-denied, называя профиль и требуемое право; сценарии покрывают отказ и разрешение"),
);
