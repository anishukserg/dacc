use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-cleanup-superseded",
    promise: NonEmptyStr::new(
        "Obsolete-code cleanup references only what is declared obsolete."
    ),
    attack: crate::anchor::attack_retirement_live_ref,
    control: crate::anchor::control_retirement_superseded_ref,
);
