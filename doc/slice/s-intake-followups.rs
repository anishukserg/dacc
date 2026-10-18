use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-intake-followups",
    title: NonEmptyStr::new("Заявки после выпуска 1.0"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "Заявки i-access-new-records, i-metrics-window, i-changelog-upgrade-notes, i-history-evidence стали работами и приземлены; исходы заявки Answered и Noted исполнены (решение 69 отвечает на i-intake-answered и i-observation-due)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
