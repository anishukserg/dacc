use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-document-drift",
    promise: NonEmptyStr::new(
        "A document does not drift from the code silently: you delete an annotated piece of code — the references to it stop building."
    ),
    attack: crate::anchor::attack_reference_deleted,
    control: crate::anchor::control_reference_live,
);
