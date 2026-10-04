use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-survey-bus-factor",
    title: NonEmptyStr::new("survey считает bus-factor"),
    thrust: crate::thrust::t_access_layer,
    outcome: NonEmptyStr::new(
        "Обследование cargo dacc survey отвечает bus-factor проекта по вкладам git-истории, и замер именован командой, а не собран руками."
    ),
    specification: crate::rfc::rfc_2026_003,
    max_radius: BlastRadius::Local,
);
