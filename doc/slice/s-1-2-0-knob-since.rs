use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-2-0-knob-since",
    title: NonEmptyStr::new("Выпуск 1.2: ручки ослабления 1.2 не судят историю задним числом"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "ручки ослабления, введённые в 1.2.0, судят коммит диапазона, чьё дерево закрепляет dacc-work не ниже 1.2.0; коммит, сделанный до них, ими не судится — в msg-check --range, push-check и перепроверке журнала; ручки 1.0 и 1.1 и коммит, который создаётся, судятся как прежде."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
