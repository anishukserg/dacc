use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-digest-invariant",
    title: NonEmptyStr::new("Инвариант RFC-0004 о digest исполняется, а не заявлен"),
    slice: crate::slice::s_agent_diag,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_004),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("У спецификации rfc_2026_004 есть запись invariant! со статусом Enforced: «digest всегда называет путь к полному журналу и точное число подавленных сообщений» держится живыми якорями на код (print и json digest) и на тест, который перебирает формы журналов (чистый, с ошибкой, с упавшим тестом, каталог, JSON) и сверяет строку source: и точное число suppressed с построенным заранее; после этого срезы s-agent-diag и s-agent-executor закрываются."),
);
