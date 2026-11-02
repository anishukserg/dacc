use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-msrv-1-99-1",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the minimum supported Rust version is 1.99.1"),
    how: NonEmptyStr::new(
        "build with Rust 1.99.1 or newer: the DACC crates declare rust-version = 1.99.1, and cargo refuses to build a crate whose rust-version is above the active rustc (a consumer on 1.99.0 runs rustup toolchain install 1.99.1, or builds at their own risk with --ignore-rust-version). A project that uses DACC sets rust-version = \"1.99.1\" in its workspace Cargo.toml, because the gate's minimum-version tier checks the project on its own rust-version and refuses it on 1.99.0 once a DACC crate requires 1.99.1, and sets channel = \"1.99.1\" in its rust-toolchain.toml and in the toolchain of its CI job"
    );
    action: UpgradeAction::Required,
);
