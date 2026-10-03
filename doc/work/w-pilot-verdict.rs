use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-pilot-verdict",
    title: NonEmptyStr::new("Вердикт пилота nerpa — записью чтения в реестре"),
    slice: crate::slice::s_pilot_verdict,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new(
            "Вердикт v0012 прочитан против критериев до старта и перенесён в реестр: запись чтения — данные об исходе, а не изменение кода"
        ),
    },
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(
        "Запись review! v-pilot-verdict несёт девять гипотез и их исход, вердикт «продолжать», открытые зазоры и что с находками стало; направление t-external-pilot закрывает исход."
    ),
);
