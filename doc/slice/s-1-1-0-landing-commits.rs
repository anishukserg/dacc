use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-landing-commits",
    title: NonEmptyStr::new("Публикация 1.1.0: фаза 1 — приземление без путей равноправно приземлению с путями"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Работа, приземлённая командой work done без путей (решение 79), считается приземлённой для каждой проверки, которая спрашивает, приземлён ли коммит работы: выдачи прав и перенос границы admission_approved_through входят в силу, как при приземлении с путями, и каждое место, найденное обходом этого класса, знает приземление self и коммиты работы; слияния судятся наравне с прочими коммитами."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
