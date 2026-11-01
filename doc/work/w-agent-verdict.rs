use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agent-verdict",
    title: NonEmptyStr::new("Вердикт канала по заранее заявленному критерию"),
    slice: crate::slice::s_agent_measure,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_004),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Анализатор журналов получает раздел запусков cargo только добавлением: прежние секции на архивной копии совпадают побайтно. После не менее чем ста запусков cargo агентами в не менее чем трёх сессиях DACC с директивой раннера повторный прогон даёт вердикт по критерию, заявленному до пилота: через cargo dacc run идёт не менее 70% запусков test, clippy, check, build и doc, а доля запусков с фильтром вывода падает с базовых 90% до не более чем 30%; иначе раннер записан не окупившимся — записью ограничения с числами, директива снимается, и направление закрыто вердиктом, а не мнением."),
);
