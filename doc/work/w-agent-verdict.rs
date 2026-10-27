use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agent-verdict",
    title: NonEmptyStr::new("Вердикт канала по заранее заявленному критерию"),
    slice: crate::slice::s_agent_measure,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_004),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("После пилотных сессий с настроенным каналом повторный прогон анализатора даёт вердикт по критерию, заявленному до пилота: при не менее чем десяти промптах пилота доля навигационных байтов результатов падает хотя бы на треть от базовой линии того же проекта, а некэшированные входные токены на промпт не растут; иначе канал записан не окупившимся — записью ограничения с числами, и направление закрыто вердиктом, а не мнением."),
);
