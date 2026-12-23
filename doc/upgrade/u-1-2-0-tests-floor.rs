use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-tests-floor",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the gate names the number of passed tests in the verdict of a full run (`tests passed N` in the line, `tests_passed` in JSON) and the new optional dacc.toml key tests_floor is a lower bound on it: below the floor the test step refuses and names the number and the floor, so a runner or an alias in .cargo/config.toml of the tree that runs no test no longer gives a green step. Without the key nothing is checked, as in 1.1. The floor is compared on a landing, `gate --full` and a tree without commit_test_profile (on the test machine too); the commit tier with a profile, the records tier and a project with gate_command (the project command replaces the test step, so there is no number) do not compare it, and the verdict says `tests floor F not checked (commit test profile, records tier or gate_command)`. The test step also pins the nextest flag --success-output=never (the output of a passing test stays out of the log, so a line it prints cannot pass for a Summary); a nextest older than the pinned tool that does not know the flag refuses loudly. Lowering or removing the key is a loosening (Dacc-Loosen); entering and raising it are not (work w-gate-tests-floor). The range checks (msg-check --range, push-check, the recheck of the journal in the gate) judge this knob only for a commit whose Cargo.lock pins dacc-work 1.2.0 or higher; a fresh landing (work land, work done) and the commit being created judge it always (work w-loosening-knob-since)"
    ),
    how: NonEmptyStr::new(
        "nothing to change: without tests_floor the behaviour is that of 1.1, and the verdict line only gains `; tests passed N` after the attacks (a script that matches the whole line, not a part of it, needs the new part). To close the gap, set tests_floor = \"<number>\" in dacc.toml to the number of passed tests of a full run (`cargo dacc gate --full`, the line `tests passed N`); a dacc.toml with the key is not read by a tool older than 1.2.0 (unknown key): upgrade first"
    );
    action: UpgradeAction::None,
);
