use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-metrics-window",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("cargo dacc metrics takes --since <revision|YYYY-MM-DD> and its answer names the window: the text output gains a first line \"window: whole history, N commits\" (with --since: \"window: since <short hash> (<committer day>), N commits\" or \"window: since <day>, N commits\", and a second line \"window applies to: …; not to: …\"), the flow object of the JSON outcome (data.flow) gains the key window right after schema, always present, an object with the keys mode (whole, rev or date), since, commit, day, commits and applies_to, the usage line of metrics gains [--since <revision|YYYY-MM-DD>], and the code since-invalid is new (a --since value that is neither a commit in the history of HEAD nor a calendar date; exit code 2)"),
    how: NonEmptyStr::new(
        "nothing to change in a consumer that reads data.flow by key name and the text output by line prefix. A consumer with a closed schema of data.flow adds the key window (an object with mode, since, commit, day, commits, applies_to), and one that takes the first line of the text output for the commits line skips the line that starts with window:. New: cargo dacc metrics --since <revision|YYYY-MM-DD> restricts landings by executor, commits per work, the service-commit share and cycle time to the commits after the revision (itself outside; a commit in the history of HEAD) or on and after the committer day, read in the timezone of the commit; any other value is a revision; a bad one is refused with since-invalid, exit 2. Without --since the numbers are those of before"
    );
    action: UpgradeAction::None,
);
