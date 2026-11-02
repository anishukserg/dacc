use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_work::Discharge;

dacc_work::obligation!("o-frozen-spec",
    title: NonEmptyStr::new("Обязательство погашается работой по спецификации"),
    discharge: Discharge::BySpecification(crate::rfc::rfc_2026_001),
    criteria: nonempty_str!["Мера решения названа."],
);
