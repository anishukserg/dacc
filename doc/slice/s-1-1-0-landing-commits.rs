use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-landing-commits",
    title: NonEmptyStr::new("Публикация 1.1.0: фаза 1 — приземление без путей равноправно приземлению с путями"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Работа, приземлённая держателем loosen — work done без путей по решению 79, work land или work done с путями, — приземляет свои коммиты для каждой проверки, которая спрашивает, приземлён ли коммит работы (работа w-grant-landed-by-work): выдачи прав и перенос границы admission_approved_through входят в силу, как при приземлении с путями; приземление, которое права не судило, покрывает только названный коммит. Слияние судится наравне с прочими коммитами (работа w-merge-loosening): по каждой ручке ослабления, которую оно вносит против каждого родителя, в commit-msg, msg-check --range, приземлении и пересмотре журнала, и приземляется work land --commit держателем loosen. Каждое место, найденное обходом этого класса, знает приземление self и коммиты работы."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
