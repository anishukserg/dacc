use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-mcp",
    title: NonEmptyStr::new("MCP-сервер слоя доступа: ручной stdio JSON-RPC"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Подкоманда cargo dacc mcp отвечает read-only инструментам навигации и digest по ручному newline-delimited JSON-RPC 2.0 поверх stdio (решение 72); ответ инструмента равен --format json одноимённой команды и не превышает её бюджета; снимок реестра пересобирается по хэшу журнала и снимку исходников, расходящийся снимок не отвечает; директивы агентов называют машинный канал рядом с командами CLI."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Crate,
);
