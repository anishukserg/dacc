use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-agent-channel",
    title: NonEmptyStr::new("Инициатива машинного канала агента: MCP и структурные диагностики"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Инициатива владельца с замером журналов сессий агентов Qwen Code и Claude Code на dacc, пилоте B и пилоте A (2026-10-27): навигация и перечитывание — 40–75% байтов результатов, диагностики cargo — 1,5–5% с тяжёлым хвостом"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 27),
    due: date!(2026, 11, 27),
    outcome: IntakeOutcome::BecameWork(crate::work::w_mcp_server),
);
