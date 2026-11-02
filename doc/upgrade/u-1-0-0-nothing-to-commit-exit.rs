use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-nothing-to-commit-exit",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("nothing to commit exits with code 5"),
    how: NonEmptyStr::new(
        "scripts that treat exit code 1 of cargo dacc commit, work or slice as nothing-to-commit must check exit code 5 (refusal code nothing-to-commit); exit code 1 remains a refusal; cargo dacc commit now passes --cleanup=strip, so a line starting with # is a comment, not a subject"
    );
    action: UpgradeAction::None,
);
