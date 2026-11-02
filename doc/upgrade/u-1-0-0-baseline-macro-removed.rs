use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-baseline-macro-removed",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("dacc_scan::declare_baseline! and the dacc_scan::baseline module (Entry, Violation, ratchet) are removed; the known debt of a tree-shape rule is a rule! record checked by dacc-rules"),
    how: NonEmptyStr::new(
        "replace a test that freezes a violation list with dacc_scan::declare_baseline! and compares it with dacc_scan::baseline::ratchet by a rule! record in the doc/rule directory: name the measure (for example Measure::FileLines { limit, test_limit }) and list every file over it in known with its measure and the discharging work, run cargo dacc emit rules, and put dacc_rules_macro::check_crate!(); in the crate root; dacc-rules applies the same strict ratchet (growth, silent shrink and a paid entry are all errors) and the gate step rules judges the whole tree; the measure of a rule! is lines, not bytes (FileLines { limit, test_limit } counts production lines of every .rs file of a member, tests apart), the limit is one number for every member that calls check_crate!(), and it cannot be set for one directory only: a ratchet over the size in bytes of the registry documents of one crate has no exact equivalent, choose a line limit and list the files over it in known, or give the ratchet up by a decision; the byte baseline also breaks by itself when introduces_norm lines are added, because the documents grow"
    );
    action: UpgradeAction::Required,
);
