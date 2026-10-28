use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-executor",
    title: NonEmptyStr::new("Исполнитель машинного канала: профиль допуска"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Профиль a-qwen — агент Qwen Code с правами авторства и приземления — введён записью admission! и одобрен приземлением держателя права loosen (решение 61): работы машинного канала приземляет исполнитель, который их строит, а не автор первых правок."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Local,
);
