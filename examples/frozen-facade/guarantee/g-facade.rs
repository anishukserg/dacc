use dacc::NonEmptyStr;

dacc::guarantee!("g-facade",
    promise: NonEmptyStr::new("Реестр на одном фасаде собирается каждым выпуском 1.x."),
    attack: crate::anchor::facade_attack,
    control: crate::anchor::facade_control,
);
