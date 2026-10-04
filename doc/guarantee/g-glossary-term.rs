use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-glossary-term",
    promise: NonEmptyStr::new("A glossary term points at an existing type."),
    attack: crate::anchor::attack_taxon_missing,
    control: crate::anchor::control_taxon_live,
);
