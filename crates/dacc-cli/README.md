# dacc-cli

The `cargo dacc` command of [DACC](https://github.com/anishukserg/dacc). It automates
three parts of the daily workflow: commit messages, the check gate, and the work log.

```text
cargo dacc commit -F <message> [--log <file>] [--timeout <seconds>] -- <paths…>
cargo dacc msg-check [--form-only] <message> | --range <range>
cargo dacc gate [--repo <directory>] [--journal-only] [<tree>]
cargo dacc rules [--format json]
cargo dacc digest <file|directory> [--format json]
cargo dacc hook pre-commit | commit-msg <message> | pre-push <remote> <url>
cargo dacc hooks install [--force]
cargo dacc work start | land | drop | state …
cargo dacc slice close <s-slug>
cargo dacc journal hash [<revision>] | import --work <w-slug> [--close-finished-slices]
```

- **The gate** checks the committed tree, not your working copy: formatting, clippy,
  tests, adversarial doctests that verify expected compiler errors, documentation, a
  build on the minimum supported Rust version, and the dependency policy. If your
  project declared its own command, it runs as a separate step and its result counts
  toward the gate's pass/fail.
- **The rules entry for CI**: `cargo dacc rules` judges the shape rules of every
  workspace member by the same code as the gate step `rules`, without a build and
  without the other steps. It prints the full list of violations by member, ends with
  `RULES OK (N members checked)` or `RULES REFUSED: <reason> [<code>]`, and exits with
  0 or 1; a stale snapshot or projection is refused with the codes of the gate, never
  reported as clean. Graph measures (`BannedEdges`, `LintsInherited`, `Acyclic`,
  `BuildScripts`) are judged when the registry compiles, not by this command, and the
  output says so. With `--format json` the last line is a `dacc-outcome` whose
  `data.rules` carries the list.
- **The digest reader**: `cargo dacc digest <file|directory>` reads an existing cargo
  log — a saved `--message-format=json` run, a gate step log, a CI log — and runs
  nothing. It answers with the structural digest: each distinct error once with its
  code, primary span and head, repeats and derivatives by count, warnings by code,
  failed tests by name with the panic place and the first lines of the message,
  passed tests by count. The `source:` line and the exact suppressed count are always
  named; a digest without them would be silent truncation. The verdict line is
  `DIGEST OK` or `DIGEST FAILED: <summary>`, the exit code is 0 or 1, and with
  `--format json` the last line is a `dacc-outcome` whose `data.digest` carries the
  same data as a `dacc-digest` object. A non-empty log with no recognized structure
  is refused with `DIGEST NOT UNDERSTOOD` (exit 2, code `digest-not-understood`),
  never read as clean. Works in any cargo tree, with no registry.
- **The work log**: the `work` and `slice` commands record events and commit them. A
  commit that only changes the log reuses the gate result for the same tree.
- **No external dependencies**: the git hook builds the tool, and the build does not
  pull in a crate graph.

The registry layout, the commit-message rules, and your project's own check commands
are configured by a `dacc.toml` file at the repository root. Without it, DACC's
defaults apply: `doc/` for the registry and `.githooks/` for the hooks.

```bash
cargo install --locked --git https://github.com/anishukserg/dacc dacc-cli
```

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).
