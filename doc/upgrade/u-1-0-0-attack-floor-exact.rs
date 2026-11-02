use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-attack-floor-exact",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("a doctest_floor set explicitly in dacc.toml is an exact count of passed attacks, not a lower bound"),
    how: NonEmptyStr::new(
        "if dacc.toml sets doctest_floor, run the gate and set the key to the number of passed attacks it reports (the count must be the same on the development toolchain and on the minimum supported Rust version); a count above the floor is now refused with a message naming the number to write; a project that does not set doctest_floor keeps the default lower bound of 20"
    );
    action: UpgradeAction::Required,
);
