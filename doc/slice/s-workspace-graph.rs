use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-workspace-graph",
    title: NonEmptyStr::new("Граф рабочего пространства судится сканом"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Снимок рабочего пространства называет вид зависимости; BannedEdges, LintsInherited, Acyclic, BuildScripts — const-утверждения скана реестра (решение 68)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
