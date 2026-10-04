use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-debt-discharge",
    promise: NonEmptyStr::new("Debt has a discharge condition."),
    attack: crate::anchor::attack_obligation_without_discharge,
    control: crate::anchor::control_obligation_with_discharge,
);
