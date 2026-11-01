use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-access-budgets",
    title: NonEmptyStr::new("Потолки ответов читающих команд"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Ответ каждой читающей команды слоя доступа укладывается в бюджет в байтах для текста и для JSON; усечение структурное и явное, поэтому результат не висит в контексте агента сотней килобайт (решение 73)."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Crate,
);
