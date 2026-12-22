use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-agent-hook-fixtures",
    title: NonEmptyStr::new("Самотест хука пилота A — 1771 строка bash; нужен самотест как данные («событие → решение»), к которому проект добавляет фикстуры своих правил"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Пилот A: журнал хука агента 2026-11-09…12-22 (10 629 записей, 17 сессий) и обсуждение с владельцем 2026-12-23. Прототип пилота — около 2000 строк на Python и самотест на 1771 строку bash."),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 12, 23),
    due: date!(2027, 3, 31),
    outcome: IntakeOutcome::Open,
);
