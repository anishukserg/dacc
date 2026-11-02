use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-rule-record",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("a script of the project that checks the shape of the tree (file length, no mod.rs, no part files, tests beside code, number of pub mod) is a rule! record: the measure is part of the record, the rule is judged by the build of every member that calls check_crate!(), by the gate step rules and by cargo dacc status; the measures are FileLines { limit, test_limit }, NoModRs, NoPartFiles, TestLocality and PubModCount { max }"),
    how: NonEmptyStr::new(
        "create doc/rule/r-<name>.rs: dacc_work::rule!(\"r-file-size\", origin: crate::adr::adr_2026_018 (the decision the script was written for), measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 }, known: &[]); known lists files already over the measure as dacc_work::Known { path: \"crates/x/src/a.rs\", measure: 612, discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_a) } where the work is live (not dropped), raising a measure or a limit is a loosening that needs a Dacc-Loosen trailer; add dacc-rules to doc/Cargo.toml and dacc-rules-macro to every member that gets RulesEntry::Macro, put dacc_rules_macro::check_crate!(); after the module documentation in its lib.rs or main.rs, run cargo dacc emit rules, then delete the corresponding checks from the script and, when nothing else is left in it, the gate_command key of dacc.toml; checks of the content of files (unwrap, impersonal prose, a changelog entry beside a corpus change) have no measure: keep them in the script or move the lintable ones to workspace lints, and keep gate_command for them; the rule applies to every member with RulesEntry::Macro with one limit, there is no limit per directory"
    );
    action: UpgradeAction::None,
);
