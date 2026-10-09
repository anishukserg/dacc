use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-tool-bootstrap",
    title: NonEmptyStr::new("Перепорождение проекций при устаревшей проекции крейта инструмента"),
    slice: crate::slice::s_self_application,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_002,
        limitation: crate::limitation::l_tool_bootstrap,
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Тест уменьшает файл крейта инструмента, не спуская запись долга, и выполняет cargo dacc emit rules — проекция перепорождается; калитка на устаревшей проекции по-прежнему отказывает. Способ выбирается решением: например, макрос в крейтах инструмента судит только рост, а строгий храповик в обе стороны остаётся калитке."
    ),
);
