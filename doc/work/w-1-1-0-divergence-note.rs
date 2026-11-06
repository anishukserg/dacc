use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-1-1-0-divergence-note",
    title: NonEmptyStr::new("work new с Divergence называет альтернативу Defect"),
    slice: crate::slice::s_release_1_1_0_ready,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_063),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("При --origin divergence ответ work new называет альтернативу Defect и критерий выбора: Divergence — для ограничений, которые проект хочет перечислить, а не плата за каждую починку. Текст — строкой примечания за WORK NEW, json — полем note объекта dacc-outcome без текстовых строк; прочие происхождения примечания не получают. Тест покрывает текст, машинный формат и отсутствие примечания у прочих происхождений."),
);
