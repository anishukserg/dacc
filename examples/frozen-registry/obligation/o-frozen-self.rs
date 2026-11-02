use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_work::Discharge;

dacc_work::obligation!("o-frozen-self",
    title: NonEmptyStr::new("Обязательство погашается работой с таким основанием"),
    discharge: Discharge::ByObligation,
    criteria: nonempty_str!["Мера решения названа."],
);
