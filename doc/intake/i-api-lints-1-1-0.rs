use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-api-lints-1-1-0",
    title: NonEmptyStr::new("Линты стандарта требуют правки восьми мест, три из них ломают публичный API 1.0: чинить в 1.1, пока выпуск не опубликован"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Ответ штаба 2026-12-13 на вопросы о циклах и ломке API (бриф d008, п. 2)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 12, 13),
    due: date!(2026, 12, 20),
    outcome: IntakeOutcome::BecameWork(crate::work::w_api_lints_1_1_0),
);
