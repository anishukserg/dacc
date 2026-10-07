use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-6-0-landing-right",
    from: NonEmptyStr::new("0.5.2"),
    to: NonEmptyStr::new("0.6.0"),
    subject: NonEmptyStr::new("work land requires the landing right"),
    how: NonEmptyStr::new(
        "set DACC_EXECUTOR to an admission profile with landing: true before cargo dacc work land; a profile without the landing right is refused with landing-denied"
    ),
);