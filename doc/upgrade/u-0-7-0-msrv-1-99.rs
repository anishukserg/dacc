use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-7-0-msrv-1-99",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("0.7.0"),
    subject: NonEmptyStr::new("the minimum supported Rust version is 1.99"),
    how: NonEmptyStr::new(
        "build with Rust 1.99 or newer: rust-version of the DACC crates is 1.99 (decision 58), because the rule macro for product crates needs proc_macro::Span::local_file; the gate's minimum-version tier now runs on 1.99.0, so install that toolchain"
    ),
);
