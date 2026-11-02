use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-verification-capacity",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the dacc.toml key wip_limit is renamed to verification_capacity"),
    how: NonEmptyStr::new(
        "rename the wip_limit key to verification_capacity in dacc.toml, keeping the value; a dacc.toml that still has wip_limit is refused at startup with a message naming the new key"
    );
    action: UpgradeAction::Required,
);
