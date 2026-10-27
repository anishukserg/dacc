use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-measure",
    title: NonEmptyStr::new("Замер токенов агента: базовая линия, счётчик трения, вердикт"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Базовая линия токенов агента зафиксирована до начала работы: анализатор журналов сессий Qwen Code и Claude Code воспроизводим из дерева проекта одной командой, ключевые числа записаны в контексте решений 71 и 72, критерий провала заявлен заранее; после пилота повторный прогон того же анализатора и счётчик трения канала дают вердикт по критерию, а не мнением."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Crate,
);
