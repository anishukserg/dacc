use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-workspace-snapshot",
    title: NonEmptyStr::new("Снимок рабочего пространства: наблюдает команда, судит компилятор"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "cargo dacc emit workspace пишет doc/workspace.tsv — члены рабочего пространства, рёбра зависимостей, наследование линтов, наличие build-скрипта; скан порождает из снимка константы членов; калитка отказывает на устаревшем снимке."
    ),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate,
);
