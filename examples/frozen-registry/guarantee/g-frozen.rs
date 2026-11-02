use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-frozen",
    promise: NonEmptyStr::new("Запись в форме 1.1 собирается каждым выпуском 1.x."),
    attack: crate::anchor::frozen_attack,
    control: crate::anchor::frozen_control,
);
