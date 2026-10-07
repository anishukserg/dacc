use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-hypothesis-criteria",
    title: NonEmptyStr::new("Критерии провала пяти гипотез записаны до проверки"),
    thrust: crate::thrust::t_external_pilot,
    outcome: NonEmptyStr::new(
        "Решение объявляет пять гипотез DACC с метрикой, порогом и критерием провала каждая — до всякой проверки; DACC.md и GUARANTEES.md ссылаются на это решение вместо списка без критериев."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Local,
);
