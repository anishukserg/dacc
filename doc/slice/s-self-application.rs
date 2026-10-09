use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-self-application",
    title: NonEmptyStr::new("DACC применяет свои правила к себе без тупиков"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Устаревшая проекция крейта инструмента не мешает собрать инструмент и перепородить её; калитка при этом остаётся строгой."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
