use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-pilot-angarabase",
    title: NonEmptyStr::new("Находки пилота AngaraBase в инструменте"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Находки пилота AngaraBase (2026-10-19) закрыты в DACC: правило видит все цели крейта, status не называет нарушения успехом, правила проверяются отдельной командой с кодом выхода, шаблон области, который ничего не выбирает, — отказ."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
