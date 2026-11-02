use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-scope-pattern-empty",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the gate refuses a rule whose scope pattern, exclusion or test path selects no file in any member, and names the pattern"),
    how: NonEmptyStr::new(
        "nothing to do for a project that has not adopted the scope of a rule (the measures ForbiddenPattern, MarkerNear and PatternInventory, and the fields scope, members and tests of 1.1): the gate step rules now refuses with rule-scope-empty, naming the rule and the pattern, a rule in which any include pattern of the scope, any exclusion (!pattern) or any test path selects no file in any member, where one live pattern used to hide the dead ones. Correct the pattern or remove it; run cargo dacc rules to see them all. An include pattern counts the files the rule really scans, an exclusion the files of the include patterns it removes, a test path the files it names. Removing a dead exclusion or test path makes the rule stricter and is free; removing or rewriting a dead include pattern needs a Dacc-Loosen trailer (scope narrowed, scope changed). Rust API: see u-1-1-0-rules-api"
    );
    action: UpgradeAction::None,
);
