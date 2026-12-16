use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-git-add-cause",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the refusal `git-add-failed` of `cargo dacc work done` prints `cause:` and the lines that git wrote to stderr (for a path that does not exist: `fatal: pathspec '<path>' did not match any files`), at most ten lines before the verdict line, as `cargo dacc commit` does; with `--format json` the lines go to stderr and the `dacc-error` of stdout is the same; in 1.1.0 `work done` gave the stderr of git to /dev/null, and the refusal said only that the tree of the future commit is not built, while its hint promised the cause in the output above (work w-git-add-cause)"
    ),
    how: NonEmptyStr::new(
        "nothing to change: the code `git-add-failed`, the exit code 1 and the last line of the verdict are the same. A script that matched the whole output of the refusal gets extra lines (`cause:` and the lines of git) before the verdict line; read the code and the last line instead. With `--format json` stdout is the same and the lines of git are on stderr. The temporary index of the command is removed on every outcome, as before"
    );
    action: UpgradeAction::None,
);
