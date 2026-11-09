use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-toil-landed-radius",
    title: NonEmptyStr::new("Норма о радиусе Toil не судит посаженную работу"),
    slice: crate::slice::s_release_1_1_0,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Выпуск DACC не заставляет проект переписывать свою историю (решение 76); emit_registry отказывает работе Toil с радиусом выше Local, даже посаженной до нормы, и пилот B при переводе вынужден понизить радиус 48 посаженных работ, что меняет её metrics и лжёт о прошлом.") },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Норма о радиусе Toil судит только работу, которая ещё не посажена и не снята: посаженная запись собирается без правок, а новая работа Toil с радиусом выше Local отказывает, как раньше, и текст называет её. Настоящая сборка держит оба случая в прямой форме и в форме фасада."),
);
