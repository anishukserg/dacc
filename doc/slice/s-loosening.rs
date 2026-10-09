use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-loosening",
    title: NonEmptyStr::new("Ослабление храповика требует причины и права"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Коммит, ослабляющий храповик, без трейлера Dacc-Loosen отвергается; работу с ним приземляет только профиль с правом loosen; ужесточение свободно."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
