use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_work::Discharge;

dacc_work::obligation!("o-frozen-decision",
    title: NonEmptyStr::new("Обязательство погашается работой по решению"),
    discharge: Discharge::ByDecision(crate::adr::adr_2026_001),
    criteria: nonempty_str!["Мера решения названа.", "Вторая мера."],
);
