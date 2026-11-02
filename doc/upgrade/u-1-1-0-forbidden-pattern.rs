use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-forbidden-pattern",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("a rule! record can forbid a token pattern: dacc_rules::Measure has a new variant ForbiddenPattern { pattern, scope, production_only }, judged by check_crate!() on lexer tokens outside comments and string literals in the files of a path-glob scope, with known debt as the number of occurrences per file; dacc_rules::Measure is now the registry form of the generic dacc_rules::MeasureOf<S> (still Copy, strings are 'static), the form of a parsed dacc.rules is dacc_rules::MeasureBuf, dacc_rules::Rule::measure is a MeasureBuf and Measure::parse is MeasureBuf::parse; the dacc.rules projection takes flag, text and list parameters with escapes (a projection without the new measure is read and written byte for byte as before); the ratchet gains the knobs scope narrowed, scope changed, pattern changed and production_only enabled; the gate step rules refuses a rule whose scope matches no file the rule scans in any member with the new code rule-scope-empty, and dacc_rules::Verdict gains the field scope_files"),
    how: NonEmptyStr::new(
        "to forbid a pattern create doc/rule/r-<name>.rs: dacc_work::rule!(\"r-no-env\", origin: crate::adr::adr_..., measure: dacc_rules::Measure::ForbiddenPattern { pattern: \"std::env::var\", scope: &[\"src/**\", \"!src/settings/**\"], production_only: true }, known: &[dacc_work::Known { path: \"crates/x/src/a.rs\", measure: 211, discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_a) }]) and run cargo dacc emit rules. The pattern is lexed like Rust (no wildcards); known counts occurrences per file, more or fewer is an error. The scope is path globs from each member's crate directory (one include at least, a leading ! excludes); a scope that matches no file in any member is refused by the gate (rule-scope-empty). Narrowing the scope, a pattern that is not a part of the old one, production_only on and a raised count need a Dacc-Loosen trailer. Rust API: u-1-1-0-rules-api; adr-2026-068"
    );
    action: UpgradeAction::None,
);
