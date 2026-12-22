use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-agent-hook-shell-parse",
    title: NonEmptyStr::new("Хук не видит команду, которую не разобрал: у пилота A около 77 % журнала — «не разобрать» (heredoc, подстановки); нужен разбор shell на Rust с heredoc и политика для непрозрачного: журнал, а подтверждение только при признаке запретного правила"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Пилот A: журнал хука агента 2026-11-09…12-22 (10 629 записей, 17 сессий) и обсуждение с владельцем 2026-12-23. Прототип пилота — около 2000 строк на Python и самотест на 1771 строку bash."),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 12, 23),
    due: date!(2027, 3, 31),
    outcome: IntakeOutcome::Open,
);
