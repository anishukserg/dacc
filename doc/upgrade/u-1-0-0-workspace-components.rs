use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-workspace-components",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the workspace is described to the registry: cargo dacc emit workspace writes the snapshot doc/workspace.tsv (members, edges, lint inheritance, build scripts), a component! record in doc/component/c-<member>.rs places every member in a subsystem and a team, and the gate steps workspace and rules judge the snapshot and the rule projections; once the snapshot exists, a member without a component! record does not compile the registry"),
    how: NonEmptyStr::new(
        "run cargo dacc emit workspace and cargo dacc emit rules and commit doc/workspace.tsv, dacc.rules and the dacc.allow files they write (cargo dacc emit all writes only AGENTS.md, and commit or work done regenerate the others); write one record per member: dacc_work::component!(\"c-nerpa-core\", member: crate::workspace::nerpa_core (the package name with underscores), subsystem: taxon!(Subsystem, Core), owner: taxon!(Team, Maintainers), rules: RulesEntry::Macro or RulesEntry::Exempt { reason: NonEmptyStr::new(\"...\") }) with use dacc_work::RulesEntry; Subsystem and Team come from the project taxonomy.rs; Macro requires dacc_rules_macro::check_crate!(); in the root of the member and the dependency dacc-rules-macro in its Cargo.toml, Exempt needs only a reason; a project without rule! records can mark every member Exempt; cargo dacc ls and show do not know component and rule yet, read doc/component and doc/rule with ripgrep"
    );
    action: UpgradeAction::Required,
);
