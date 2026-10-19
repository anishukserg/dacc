use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-pilot-scope-glob-empty",
    title: NonEmptyStr::new("Шаблон области, который не выбирает ни одного файла ни в одном члене, принимается молча, пока остальные шаблоны правила что-то выбирают; прежний скрипт AngaraBase отказывал на пропавшем закреплённом файле"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Пилот AngaraBase, находка D5 (a-claude-sonnet, 2026-10-19)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 19),
    due: date!(2026, 11, 16),
    outcome: IntakeOutcome::BecameWork(crate::work::w_scope_glob_empty),
);
