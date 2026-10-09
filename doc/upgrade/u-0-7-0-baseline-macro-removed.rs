use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-7-0-baseline-macro-removed",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("0.7.0"),
    subject: NonEmptyStr::new("dacc_scan::declare_baseline! and the dacc_scan::baseline module (Entry, Violation, ratchet) are removed; the known debt of a tree-shape rule is a rule! record checked by dacc-rules"),
    how: NonEmptyStr::new(
        "replace a test that freezes a violation list with dacc_scan::declare_baseline! and compares it with dacc_scan::baseline::ratchet by a rule! record in the doc/rule directory: name the measure (for example Measure::FileLines { limit, test_limit }) and list every file over it in known with its measure and the discharging work, run cargo dacc emit rules, and put dacc_rules_macro::check_crate!(); in the crate root; dacc-rules applies the same strict ratchet (growth, silent shrink and a paid entry are all errors) and the gate step rules judges the whole tree"
    ),
);
