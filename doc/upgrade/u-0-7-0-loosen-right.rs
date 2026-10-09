use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-7-0-loosen-right",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("0.7.0"),
    subject: NonEmptyStr::new("the Rights of every admission! record gains the field loosen; work land refuses a commit that loosens the ratchet to a profile without it"),
    how: NonEmptyStr::new(
        "add `loosen: false` to the rights of each admission! record, and `loosen: true` only for the profile that may land a commit carrying a Dacc-Loosen trailer; a record without the field no longer compiles; optionally set loosen_requires_signature = \"true\" in dacc.toml to require a signed loosening commit (git verify-commit)"
    ),
);
