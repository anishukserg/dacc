use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-harness-targets",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the test step of the gate refuses, naming the target, when the manifest of a workspace member declares harness = false ([lib], [[bin]], [[test]], [[bench]] or [[example]]) for a target that the new optional dacc.toml key harness_false_targets does not name: nextest reads a target with a main of its own that answers nothing to --list as a binary without tests and does not run it, so such a target gave a green step with 0 tests. The key is a list of names separated by spaces, each target, member/target or member/kind/target (kind is lib, bin, test, bench or example), and every name must match exactly one target with harness = false in the workspace, in any form (a name of two or more targets refuses, naming them: write the narrowest form that tells them apart, member/target, or member/kind/target for targets of different kinds that share a name in one member (a `[[test]]` and a `[[bench]]`, `[lib]` and a `[[bin]]`)); a name with no such target refuses too, and so does a manifest that writes harness = false outside a target table (a dotted key, an inline table). The check is the same on the test machine; a project with gate_command does not run it. Adding a name to the key is a loosening (Dacc-Loosen), removing one is not. A named target that stays silent on --list is not run: only tests_floor catches it (limitation l-harness-named-silent; work w-nextest-harness-silent); The range checks (msg-check --range, push-check, the recheck of the journal in the gate) judge this knob only for a commit whose Cargo.lock pins dacc-work 1.2.0 or higher; a fresh landing (work land, work done) and the commit being created judge it always (work w-loosening-knob-since)"
    ),
    how: NonEmptyStr::new(
        "a tree with a target harness = false does this before its first gate run on 1.2.0: teach the target to answer --list --format terse (libtest-mimic and criterion do; a bare main does not) and name it in harness_false_targets in dacc.toml (target, member/target or member/kind/target, so that the name matches exactly one target with harness = false in the workspace; for [lib] the package name), or set gate_command. Until then the test step refuses with the target named; a tree without such a target changes nothing. A dacc.toml with the key is not read by a tool older than 1.2.0 (unknown key): upgrade first"
    );
    action: UpgradeAction::Required,
);
