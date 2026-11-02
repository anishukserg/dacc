use dacc::{nonempty_str, Discharge, NonEmptyStr};

dacc::obligation!("o-facade",
    title: NonEmptyStr::new("Обязательство образца фасада погашается работой с таким основанием"),
    discharge: Discharge::ByObligation,
    criteria: nonempty_str!["Мера обязательства названа."];
);
