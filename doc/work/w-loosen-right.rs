use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-loosen-right",
    title: NonEmptyStr::new("Право loosen у профиля допуска"),
    slice: crate::slice::s_loosening,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_061),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Rights получает поле loosen; work land отказывает профилю без права, если коммит работы ослабляет храповик; loosen_requires_signature в dacc.toml требует подписанного коммита; шаг upgrade!; тест на отказ и на приземление с правом."
    ),
);
