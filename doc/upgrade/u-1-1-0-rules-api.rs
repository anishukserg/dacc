use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-rules-api",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "the Rust API of the rules changed: the enum dacc_rules::Measure of 1.0 is removed and the name Measure is now a type alias of MeasureOf<Static>, the registry form of the generic enum MeasureOf, with new variants, dacc_rules::Rule and Verdict are #[non_exhaustive] and Rule::measure is a MeasureBuf, check_crate refuses a rule limited to members (check_member takes the member name), dacc_work::Rule and dacc_scan::rules::ScannedRule have new fields, and dacc_scan::ScanError has the variant StaleSnapshot"
    ),
    how: NonEmptyStr::new(
        "only Rust code that uses dacc_rules, dacc_work::Rule or dacc_scan::rules needs these edits; records need none. (1) Measure is an alias of MeasureOf<Static>: a match on Measure, MeasureOf or Ty needs `_`. (2) dacc_rules::Rule and Verdict are #[non_exhaustive]: build a Rule with Rule::new(id, measure) and with_members, with_scope, with_tests; read a Verdict by field or `..`. Rule::measure is a MeasureBuf: replace Measure::parse(kind, params) by MeasureBuf::parse, turn a registry measure into one with measure.to_buf()?; Rule::loosened_by replaces MeasureBuf::loosened_by. (3) check_crate refuses a rule with members: call check_member(member, crate_dir, root_file, rules, allow). (4) Add members: &[], scope: &[], tests: &[], inventory: &[] to each dacc_work::Rule literal, Vec::new() to each dacc_scan::rules::ScannedRule literal. (5) A match on dacc_scan::ScanError needs `_` or StaleSnapshot"
    );
    action: UpgradeAction::Required,
);
