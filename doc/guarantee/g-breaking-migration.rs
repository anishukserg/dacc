use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-breaking-migration",
    promise: NonEmptyStr::new("A breaking change carries a migration step."),
    attack: crate::anchor::attack_breaking_without_migration,
    control: crate::anchor::control_breaking_with_migration,
);
