use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-msrv-1-99",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("the minimum supported Rust version is 1.99"),
    how: NonEmptyStr::new(
        "build with Rust 1.99 or newer: rust-version of the DACC crates is 1.99 (decision 58), because the rule macro for product crates needs proc_macro::Span::local_file; the gate's minimum-version tier now runs on 1.99.0, so install that toolchain; set channel = \"1.99.0\" in rust-toolchain.toml, rust-version = \"1.99.0\" in the workspace Cargo.toml and the toolchain of the CI job; expect new lints of the newer clippy in a project that denies pedantic, for example assert_is_empty (replace assert!(x.is_empty()) by assert_eq!(x, expected) or assert_eq!(x.len(), 0), and assert!(!x.is_empty()) by assert_ne!(x.len(), 0)); the gate runs your own gate_command and clippy, so fix them before the first commit"
    );
    action: UpgradeAction::Required,
);
