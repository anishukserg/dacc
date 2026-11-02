use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-gate-nextest",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the test step of the gate runs cargo nextest run instead of cargo test, and the gate refuses when cargo-nextest is not installed (decision 74, work w-gate-nextest)"),
    how: NonEmptyStr::new(
        "a project without its own gate_command (the command replaces the cargo steps) installs cargo-nextest 0.9.123 or newer before the first gate run (older ones refuse on --cargo-message-format): cargo install --locked cargo-nextest. Without it the gate refuses with start-error, exit 2, before fmt and clippy, and does not fall back to cargo test. The test step is cargo nextest run --all-targets; .config/nextest.toml applies, but the step pins retries 0, profile default and no fail-fast. Doctests, the error-code probe, the minimum-version build and --red-before keep cargo test. test.log is now cargo's JSON mixed with nextest output: read it with cargo dacc digest <log>. Tests that share a port or a directory need a test group with max-threads = 1, not retries. A harness = false target must answer --list (criterion does) or the project sets gate_command; adr-2026-074"
    );
    action: UpgradeAction::Required,
);
