use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-subject-axis",
    title: NonEmptyStr::new("Предмет правила виден в гарантиях, калитке и survey"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "GUARANTEES.md несёт столбец предмета; шаги калитки объявляют предмет в help --format json; survey считает правила продукта по предмету и правила о форме вне компилятора."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Crate,
);
