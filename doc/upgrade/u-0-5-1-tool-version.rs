use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-5-1-tool-version",
    from: NonEmptyStr::new("0.5.0"),
    to: NonEmptyStr::new("0.5.1"),
    subject: NonEmptyStr::new("a version drift between the tool and the tree is refused"),
    how: NonEmptyStr::new(
        "install the tool at the version the tree pins in its Cargo.lock: the mutating commands and the gate answer tool-version-drift until the two agree"
    ),
);
