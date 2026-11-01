use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-1-1-0-msrv-1-99-1",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the minimum supported Rust version is 1.99.1"),
    how: NonEmptyStr::new(
        "build with Rust 1.99.1 or newer: rust-version of the DACC crates is raised from 1.99 to the patch release 1.99.1 as a project decision, the code itself uses nothing that 1.99.1 added; cargo refuses to build a crate whose rust-version is above the active rustc, so a consumer on 1.99.0 installs 1.99.1 (rustup toolchain install 1.99.1) or builds at their own risk with --ignore-rust-version; inside the DACC repository rust-toolchain.toml pins the same 1.99.1 (with the rustfmt and clippy components), and because the gate's minimum-version tier reads rust-version, one toolchain now serves development, the minimum tier and the probe project of the full-gate tests, so running the suite needs no older toolchain than the one the project pins; a project that uses DACC sets rust-version = \"1.99.1\" in its workspace Cargo.toml, because the gate's minimum-version tier checks the project on its own rust-version and refuses it on 1.99.0 once a DACC crate requires 1.99.1, and sets channel = \"1.99.1\" in its rust-toolchain.toml and in the toolchain of its CI job"
    ),
);
