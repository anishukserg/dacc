use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-members-glob",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the members of a rule are name patterns, * for any substring, ? for one character and a leading ! for an exclusion, and every element must select a member of the workspace snapshot or the registry scan refuses the rule"),
    how: NonEmptyStr::new(
        "write members as name patterns: members: &[\"*\", \"!engine-*\"] is every member but the engine crates and members: &[\"engine-*\"] only the engine crates, so a crate added later falls under the rule without touching the record; * is any substring (empty too), ? is one character, a leading ! excludes (the exclusion wins, the order does not matter), the name is matched whole, at least one include is needed, ** [ { / a space and a late ! are refused, a name without signs means what it meant; the registry scan refuses an element that selects no member of doc/workspace.tsv, an exclusion that removes no selected member and a list that leaves no member; members are compared by text: a removed include or an added exclusion is members narrowed, a rewritten pattern or one plain name replaced by another is members changed; dacc_rules gains members_fault"
    );
    action: UpgradeAction::None,
);
