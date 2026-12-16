use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-gate-color",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the gate gives CARGO_TERM_COLOR=never to every process of its steps: the cargo steps, the attacks, the project command (gate_command), the extra steps of a project (step_<name>_command) and the test step on the test machine (set there after the environment file of the machine, so the file does not override it); in 1.1.0 the gate passed the color of the user environment on, and with CARGO_TERM_COLOR=always the attacks step refused an unchanged tree with `attacks log is inconsistent` (the Doc-tests header of the log came with ANSI escape sequences). The variable of the environment is older than `[term] color` of the cargo configuration, so the color set there is off in the gate steps as well (work w-gate-color)"
    ),
    how: NonEmptyStr::new(
        "nothing to change in a project that only reads the gate's verdict: the verdict and the digest of a failed step are the same with or without color in the environment. The step logs in target/gate-tree (and the output of a step on the screen) are plain text now; a script of the project that read ANSI colors from them, or an extra step that wanted the color of the user environment, sets its own: pass --color always to the cargo command inside the step script. The cargo runs that the tool starts around the gate get never as well: cargo test of work land --red-before, cargo deny of cargo dacc push-check and the cargo run of an external gate that the hook starts. The color of the cargo that you run yourself (cargo build, cargo dacc run) is not touched"
    );
    action: UpgradeAction::None,
);
