use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-gate-diag",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("a gate step refusal shows the digest of decision 71 instead of a window of lines, and the gate steps that run rustc write structured logs"),
    how: NonEmptyStr::new(
        "nothing to change in a project that only reads the gate's verdict. The gate now passes --message-format=json to clippy, test, doc, the minimum-version check and the journal check, so their logs in target/gate (clippy.log, test.log, doc.log, msrv-check.log, journal-check.log) are JSON lines mixed with libtest text: a script or CI step that greps them for error lines reads cargo dacc digest <log> instead (each distinct error once with its code, span and head, failed tests with the panic place, the exact suppressed count). The gate prints the same digest when such a step fails. attacks.log, msrv-attacks.log, cargo fmt --check, cargo deny and gate_command are unchanged; see adr-2026-071"
    );
    action: UpgradeAction::None,
);
