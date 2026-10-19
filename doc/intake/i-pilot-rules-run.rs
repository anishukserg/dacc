use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-pilot-rules-run",
    title: NonEmptyStr::new("Правила нельзя проверить отдельно: калитка — 19 шагов с fmt, clippy и тестами продукта, а status обрезает перечень нарушений и выходит с кодом 0; пилоту понадобился свой скрипт поверх status --format json"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Пилот AngaraBase, находка D4 (a-claude-sonnet, 2026-10-19)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 19),
    due: date!(2026, 11, 16),
    outcome: IntakeOutcome::BecameWork(crate::work::w_rules_command),
);
