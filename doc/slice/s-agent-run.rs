use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-run",
    title: NonEmptyStr::new("Запуск cargo через dacc: раннер и digest его форматов"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Команда cargo dacc run одним вызовом запускает cargo из закрытого списка глаголов, сохраняет полный журнал и печатает digest и путь к журналу (решение 73); digest читает и short-формат, и вывод cargo nextest, поэтому раннер работает и там, где сборка идёт через nextest; директивы агентов называют раннер вместо запуска cargo с фильтрами вывода."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Crate,
);
