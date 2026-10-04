use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-investigation-no-code",
    promise: NonEmptyStr::new("An investigation does not add code to the project."),
    attack: crate::anchor::attack_inquiry_lands_code,
    control: crate::anchor::control_inquiry_timeboxed,
);
