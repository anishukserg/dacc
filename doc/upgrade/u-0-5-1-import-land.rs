use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-5-1-import-land",
    from: NonEmptyStr::new("0.5.0"),
    to: NonEmptyStr::new("0.5.1"),
    subject: NonEmptyStr::new("journal import lands only what is attested"),
    how: NonEmptyStr::new(
        "name each landing: --land <work> for the last commit carrying its trailer, --land <work>=<commit> for a named commit; without --land the import refuses and names the candidates"
    ),
);
