use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-7-0-admission-approved-through",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("0.7.0"),
    subject: NonEmptyStr::new("a grant of rights in an admission! record counts only when a profile holding loosen has landed it; a project with admission records older than this rule sets the boundary of approved history"),
    how: NonEmptyStr::new(
        "set admission_approved_through in dacc.toml to the commit the upgrade starts from (a hexadecimal commit hash): grants in that commit and its ancestors count as approved without landing; this is a loosening, so the commit carries a Dacc-Loosen trailer and is landed by a profile holding loosen (the maintainer); without the key every earlier grant is refused as unlanded-grant until a profile holding loosen lands it; a boundary that names no commit is refused as approved-through-unresolved"
    ),
);
