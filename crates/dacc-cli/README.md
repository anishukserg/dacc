# dacc-cli

The `cargo dacc` command of [DACC](https://github.com/anishukserg/dacc). It automates
three parts of the daily workflow: commit messages, the check gate, and the work log.

```text
cargo dacc init [--doc <directory>] [--dry-run] [--format json]
cargo dacc commit -F <message> [--log <file>] [--timeout <seconds>] [--commit-tier] -- <paths…>
cargo dacc msg-check [--form-only] <message> | --range <range>
cargo dacc gate [--repo <directory>] [--journal-only] [--full | --nightly] [--commit-tier] [<tree>]
cargo dacc rules [--format json]
cargo dacc emit all|workspace|rules|changelog [--check] [--format json]
cargo dacc show <id> [--full] [--format json]
cargo dacc refs <id> [--full] [--format json]
cargo dacc find <text> [--full] [--format json]
cargo dacc brief [--full] [--format json]
cargo dacc where --file <path> [--full] [--format json|xml]
cargo dacc digest <file|directory> [--full] [--format json]
cargo dacc run <test|clippy|check|build|doc|nextest> [cargo args] [--format json]
cargo dacc sweep [--dry-run] [--format json]
cargo dacc push-check [<remote|url>] [--tip <rev>] [--format json]
cargo dacc hook pre-commit | commit-msg <message> | pre-push <remote> <url>
cargo dacc hooks install [--force]
cargo dacc work start | land | drop | state …
cargo dacc slice close <s-slug>
cargo dacc journal hash [<revision>] | import --work <w-slug> [--close-finished-slices]
```

- **`init`** starts DACC in a git tree: a registry crate on the facade `dacc` as a workspace member, `dacc.toml`, `AGENTS.md`, drafts of the first records and the command that lands the first work. The root manifest is edited line by line, every refusal comes before the first write, and `--dry-run` names the same paths without writing. See "For a person starting a project" in [DACC.md](../../DACC.md).
- **The gate** checks the committed tree, not your working copy: formatting, clippy,
  tests, adversarial doctests that verify expected compiler errors, documentation, a
  build on the minimum supported Rust version, and the dependency policy. The tests
  run with `cargo nextest run`, so `cargo-nextest` must be installed
  (`cargo install --locked cargo-nextest`): without it the gate refuses before its
  first cargo step and does not fall back to `cargo test`. The `.config/nextest.toml`
  of the tree applies (test groups, time limits) but cannot change the verdict: the
  gate pins retries, the default filter, an empty test set and the output levels,
  and clears the nextest environment. The dependency policy needs `cargo-deny`. If
  your project declared its own command (`gate_command`), it replaces the cargo
  steps, needs neither tool, and its result counts toward the gate's pass/fail.
- **The journal lock** (from 1.2.0): `cargo dacc commit` and `cargo dacc work done` wait for the journal lock of the clone (`.git/dacc-journal.lock`) before the commit lock, the order that every command writing the journal already had, so a long `regen_command` of one command cannot pick up the event another command has just written (it used to take that event into its own commit, and the writer then found nothing to commit). The wait is `DACC_JOURNAL_LOCK_WAIT` seconds, by default the wait of the commit (`--timeout`, 600 s); a refusal is `lock-not-acquired` (`journal write is locked: …`). `work done` holds the lock around the regeneration only and takes it again to write the journal. A rollback of a journal write that the commit refused no longer erases an event that is already in HEAD or a file that changed after the command wrote it: it prints `journal rollback skipped: <why>` and leaves both alone.
- **The review snapshot guard** (from 1.2.0): `cargo dacc commit` of the content of a work (not the journal, not the work records, not a review record under `<doc>/review/`) prints a line before `next:` when `refs/dacc/reviewed/<w-slug>` of that work hangs and the message carries `Dacc-Work: <w-slug>`. A review of a snapshot does not land (`review-not-durable`, the snapshot is outside the history). When the tree of the commit is the tree of the snapshot (with the forgiveness of the binding of a review: review records, journal, derived files, a raised `doctest_floor`, upgrade notes) the line is a `note:` that the review must name this commit; when the trees differ it is a `warning:`: the review must name a commit of the history, this one or a later content commit, and a new snapshot only helps to read it. The commit always goes through, the exit code and the verdict stay; there is no key, and the line is not in `--format json`. A snapshot of another work is not a reason.
- **The test machine** (from 1.2.0): a clone can send the tests step of the gate to one machine over ssh. The address is a local git setting of the clone, not a key of `dacc.toml` (the machine belongs to the workplace, and a host name should not reach a public repository): `git config --local dacc.testHost <ssh destination>`, `dacc.testDir <absolute directory on the machine>` and, optionally, `dacc.testEnv <file on the machine>` that the machine sources before the run (a toolchain `PATH`, say). Without `dacc.testHost` the step runs here, exactly as before. Only a gate over an export of a commit (the pre-commit hook, `work land`) goes to the machine: the gate copies exactly the checked tree with `rsync` under a lock of the machine directory (content-compared, so a tree changed on the machine is copied back), and one ssh session under the same lock compares the versions of `rustc`, `cargo` and `cargo-nextest` and the listing of the tree (path, content hash, links, executable bit) with the local ones, and only then runs `cargo nextest run` with the same arguments and a cleared environment; the log and the failed test names come back as from a local run. Different tool versions or a tree that is not the checked one refuse the gate, a refusal is not a local run; a machine that does not answer, a failed copy, a lost connection or a busy lock print a line and the tests run here, never silently skipped. ssh runs with `BatchMode`, and the end of the gate's input to ssh (the gate was killed, the connection dropped) removes the processes of the run on the machine — its session; a process that left the session is not removed. The other steps run here. The machine keeps a directory per local build directory of the gate, `<dir>/gate/<name>-<hash>/{tree,target}`, where the hash is taken from the name of this computer and the absolute path of the build directory, so linked worktrees and clones that share the setting do not share a directory and the next run of the same one is warm; the directories under `<dir>/gate/` can be deleted at any time, the next gate builds them again. The name and the directory of the machine do not reach the committed files (journal, verdict, records); the tail of the test log that the gate prints to the terminal may contain paths of the machine. Only the versions of the tools are compared: system libraries of the machine may differ.
- **The three tiers of the gate**: the pre-commit hook runs the *commit tier* (formatting,
  clippy, tests, the code probe, the attacks, documentation); `gate --full`, which
  `work land` and `work done` run, adds the *full tier* (the build and the attacks on
  the minimum supported version, the dependency policy). A commit whose paths are all
  registry records gets a third, shorter *records tier*: the same steps of form and
  freshness (links, journal, generated files, rules, changelog, intakes, levels) and
  formatting, then clippy, tests and documentation of the registry crate and of the
  workspace crates that depend on it (any kind of dependency, by `cargo metadata`), but
  neither the code probe nor the attacks. The list of paths is closed and read from the
  registry directory of `dacc.toml`: the `adr`, `rfc`, `thrust`, `slice`, `work`, `review`,
  `limitation`, `obligation`, `upgrade`, `intake` and `invariant` directories, the journal
  (`journal.toml` and the `journal` directory), `CHANGELOG.md`, `AGENTS.md` and the
  `derived_paths` of `dacc.toml` (list only generated files that are not code there).
  Everything else — `rule`, `component`, `admission`, `level` and `guarantee` records, the
  taxonomy, `build.rs`, `lib.rs`, manifests, the workspace snapshot and the rules
  projections, `dacc.toml` — takes the commit tier, and so do a mixed commit, a rename
  across the boundary (both sides are judged), a deletion outside the list, the first
  commit, a merge, a commit whose paths cannot be read, a project with `gate_command`,
  and a commit whose journal adds a `landed` event (found by parsing the journal, not by
  the path). `cargo dacc commit --commit-tier` and `DACC_COMMIT_TIER=1 git commit`
  ask for the commit tier explicitly. A registry that is not a member of the workspace,
  or an unreadable `cargo metadata`, sends the records tier back to the commit tier with
  the reason printed. The verdict names the tier: `GATE OK (records tier: N of M;
  checked: <packages>)`, and `tier` and `packages` in JSON; the other verdicts are
  unchanged. The records tier tests only what Cargo says depends on the registry: a crate
  that reads registry files without a dependency on it is not tested by such a commit.
- **Extra steps of the project**: `dacc.toml` may add commands to the gate with flat keys
  (the file has no tables): `extra_steps = "cov lint"` lists the names, and for each name
  `step_<name>_command` (a program and arguments, no shell) and `step_<name>_tier`
  (`commit`, `land` or `nightly`) are required, `step_<name>_timeout` (seconds; the timeout
  and a killed gate reach the process group of the step only, not a process that left it
  with `setsid` or runs in a group of its own) and `step_<name>_version` (the text that
  `<program> --version` must start with and the version must end there: a letter or a digit
  right after it refuses `0.2.10` under the pin `0.2.1`; for `cargo <sub> …` the program is
  `cargo <sub>`) are optional; quotes in the command are refused, put such a command in a
  script. A step runs with `CARGO_TARGET_DIR` of the tree of the gate,
  `RUSTUP_AUTO_INSTALL=0` and `CARGO_TERM_COLOR=never`. The steps run after the built-in
  ones, also after `gate_command`: `commit` steps in the commit and the full tier, `land`
  steps with `--full` only, `nightly` steps only with `cargo dacc gate --nightly`, and then
  nothing else runs. The records tier and `--journal-only` run none. The built-in count
  stays as it was and the extra steps are named beside it: `GATE OK (16 of 16; extra 1 of 1;
  attacks 20)` (`extra_passed` and `extra_total` in JSON, only with extra steps); a nightly
  run says `GATE OK (nightly tier: 2 of 2; steps: cov, lint)`. The pre-commit hook of a tree
  with a tool of its own prints this line whole: it reads the JSON of the external gate back
  and prints the text of the same verdict. A
  step that is not done in its timeout is killed with its whole process group (`TERM`, then
  `KILL` after 15 s; `timed out after N s`); a gate that is itself killed takes the group of
  its step with it within seconds; the gate prints the step verdict first and at most 8 KB
  of its output (the first line and the tail, the middle cut with `… shown X of Y bytes …`), and keeps
  the whole output in `extra-<name>.log` next to the logs of the gate. Every edit of the keys
  of the steps is a loosening (`Dacc-Loosen`, the loosen right; decision 82, "Fourth", work
  `w-rules-protection`): text does not tell a tightening from a loosening, so an added or
  removed step, a changed command, a tier or a timeout changed in either direction (also a
  timeout set or removed), a version pin entered, changed or removed and a changed order of
  the steps each name a knob (`extra step `a` added`, `… tier raised (land → commit)`,
  `… timeout lowered (60 s → 30 s)`, `… version pin set (tool 1)`, `extra steps reordered`).
  An edit that leaves the steps as they were (key order, comments, spaces) is free.
  `step_<name>_baseline` (a file of the tree, one path from the root) turns the step into a
  baseline step (work `w-gate-baseline`): the step prints lines `key<TAB>description` to
  stdout (stderr is not read, except by the adapters `cargo-dupes`, `rustqual-cycles` and `find-dup-defs`; a blank line is skipped), and when the step itself passed, the
  gate compares the keys with the lines of the baseline file. A key that is not in the
  baseline refuses the step and is named with its description; a key that is in the baseline
  but not in the output refuses only a full run (`gate --full`, a landing): the same commit
  deletes it, and a commit tier of the hook or a nightly run does not judge it. The
  description is only printed, a changed description is not a new line. A line without a
  TAB, a repeated key in the baseline and a missing baseline file refuse with the place
  (`output line N`, `path:N`, `baseline file not found: path`); an empty file is an empty
  baseline. A long list names three keys and shows twenty lines, the rest is counted
  (`and K more`). The answer of the gate on a baseline step opens with its verdict, the
  `extra step <name>: ok in N s` line only after the comparison passed, and a refusal with its
  list stays within the 8 KB of any step answer. The gate reads the stdout of the step from its
  own descriptor, so a step that deletes `extra-<name>.out` or the build directory hides
  nothing, and an unreadable stdout is a refusal, not an empty output. The gate never writes
  the baseline: the stdout of the step is kept in `extra-<name>.out`, its stderr in
  `extra-<name>.log`. The baseline only shrinks: a line added
  to the file of a baseline named in the settings of the parent is a loosening
  (`quality baseline grew: <path>`; deletions and reordering are free; the growth is judged by
  whole lines, so a changed description under the same key is a knob too), a baseline key removed
  or changed is a loosening (`extra step `a` baseline removed (<path>)`, `… changed (<old> →
  <new>)`), a key entered on a step without one is a tightening and free.
  `step_<name>_adapter = "cargo-metadata"` (work `w-transitive-deps-baseline`; needs
  `step_<name>_baseline`, another value is refused) reads the stdout of the step as the JSON
  of `cargo metadata --format-version 1 --locked --offline` and builds the lines of the
  baseline from it: `name:source<TAB>transitive` (source is `registry`, `git` or `path`) for
  every package that is not a member of the workspace and not a direct dependency of a member
  (any kind), sorted by key. The source is a part of the key: a changed source of a known
  package is a new line, two sources of one name are two lines, two versions of one source
  are one line. Metadata that cannot be read, or without the dependency graph (`--no-deps`:
  `resolve` is `null`), refuses the step. The
  comparison with the baseline file is the one above. A removed or changed adapter is a
  loosening (`extra step `a` adapter removed (cargo-metadata)`, `… adapter changed (<old> →
  <new>)`), the key entered on a step is free, except the adapter `find-dup-defs` (below), which
  reads the exit code 1 of the step as a report: setting it on a step that had no adapter is the
  loosening `extra step `a` adapter set (find-dup-defs: …)`.
  `step_<name>_adapter = "cargo-dupes"` (work `w-gate-dupes`) reads the output of
  `cargo dupes -p . --format json --min-lines 5` (two or three JSON documents in a row) and
  the stderr of the step: the gate passes the journal of the step, which holds stderr only,
  and does not run the step twice. The lines are the subgroups of the exact groups: members of
  one fingerprint whose bodies, read from the tree (`line_start..=line_end`, comments removed;
  the body is the text between the first `{` and the last `}` of the member, so the signature
  and a tail such as `;` or `)` after the `}` of a closure are cut; whitespace is then removed),
  are equal and have at least five non-empty lines; a
  line is `<fingerprint>|<file>|<name>` (a closure is named `closure`, so closures of one
  fingerprint in one file are one key: a new copy beside a known one in the same file is not
  seen) with the description
  `group of N: file:lines, …`. A stderr line that begins with `Warning:` (so `cargo-dupes`
  reports a file it did not read or parse), output that is not the
  documents, text after them, or a count `exact_duplicate_groups` that differs from the
  length of the groups refuses the step. The step needs `cargo-dupes 0.2.1` installed where
  the gate runs (pin it with `step_<name>_version = "cargo-dupes 0.2.1"`). The files
  `dupes.toml` and `.dupes-ignore.toml` (the latter is written by `cargo dupes ignore`) switch
  the check off, so an edit of either, in any directory, is a protected file knob (see
  Rules protection).
  `step_<name>_adapter = "rustqual-cycles"` (work `w-gate-cycles`) reads the output of the
  script `tools/gate/cycles` (the model of such a script: POSIX sh, `set -eu`, no new tools):
  for each member of `doc/workspace.tsv` it runs `rustqual --json --no-fail --config /dev/null
  <directory of the root of the member>` (the directory of the root file in the third
  column of the snapshot: `src/lib.rs` is `<member>/src`, `lib.rs` is `<member>`) and prints one
  document `{"member":"<name>","report":<the output>}` per member, with the exit code of
  rustqual when it is not 0; `--version` answers `rustqual --version`, which the gate compares
  with `step_<name>_version = "rustqual 1.8.3"`. rustqual finds `rustqual.toml` in the
  directory and in every directory above it; `--config /dev/null` switches that off, so a file
  outside the tree cannot turn the coupling analysis off; the refusal on a report without
  `coupling` now guards against an edit of the script and a report with no coupling analysis
  (a broken `.rs` file). The lines are the modules in cycles: `<member>::<module>` with the
  description `cycle of N: a, b, c, and K more`; a cycle is read from the edges
  `use crate::<module>…` at the top level of a file, as rustqual 1.8.3 builds them: a link by a
  path (`crate::x::f()`), `use super::x` or a `use` inside a function or an inline `mod {}` gives
  no edge, and the step does not see such a cycle (limitation `l-cycles-use-edges`, accepted).
  The path `doc/workspace.tsv` of the snapshot is set in the script by this project; a project
  with another `doc` directory edits the path in its script, or the adapter refuses on the set
  of members. The step needs
  `rustqual 1.8.3` installed where the gate runs. The adapter refuses on: no documents; a
  document that is broken or empty, or text after them; a report without `coupling` or with
  `cycles` of another form; the set of `member` that differs from the snapshot or a repeated
  member; a stderr line that begins with `Warning:`. A new module in a cycle is a refusal of
  the step, one that left a cycle shortens the baseline (a refusal of a full run, until the
  line is removed). The project lists the script in `quality_files`, so an edit of it is a loosening knob.
  `step_<name>_adapter = "find-dup-defs"` (work `w-gate-dup-defs`, from 1.2.0) reads the output of
  `find-dup-defs --only rs --json --error-thickness <N> <directory>…` and the stderr of the step.
  The threshold and the directories are the project's own lever and stand in the command of the
  step; the adapter sets and reads neither, so editing the command (raising the threshold,
  dropping a directory) is the loosening knob `extra step `a` command changed`, and the
  baseline file grows only with `Dacc-Loosen`. A command to copy, with the pin and the
  baseline:
  `step_dup_defs_command = "find-dup-defs --only rs --json --error-thickness 0.3 crates"`,
  `step_dup_defs_version = "find-dup-defs 0.19.7"`, `step_dup_defs_baseline =
  "tools/baseline/dup-defs.txt"`, `step_dup_defs_adapter = "find-dup-defs"`; list there the
  directories of every member of the workspace (`doc/workspace.tsv`), and no other. The tool
  exits with 1 when its output holds an ERROR cluster: for this adapter, and only for it, code 1
  is the report the adapter judges, any other code except 0 refuses the step as for every
  step. The output is one JSON document `{"groups": […], "summary": {"total": N}}`; the finding
  is a member of a cluster of `severity` ERROR (WARNING and INFO give no line; the threshold
  `--error-thickness` turns an ERROR of a thinner cluster into a WARNING). A line is
  `<kind>|<member name>|<file>` (the file from the root of the tree; when a file holds several
  members of one kind and name, in one cluster or in several, the second by line order gets
  `|#2`, the third `|#3`) with the description `<cluster name>: also in <the other files of the
  cluster>`. The tool gives no name of a member in its JSON, and the name of a cluster of the
  passes cross-name and type-3 is made of the names of its members, so the adapter reads the
  name of a member from the tree: the line `file:line` is the line of its definition (`fn`,
  `const`, `static`, `struct`, `enum`, `type`, `trait`, `union` or `mod`, after the visibility and
  the modifiers; a raw identifier is read whole: `r#type`). The definition line holds the
  visibility, the modifiers, the word of the definition and the name together, as rustfmt writes
  it; a line that holds no definition, an attribute on that line (`#[inline] pub fn a`) or a
  `pub` on a line of its own refuses the step with `file:line`; for a one-line wrapper (`mod
  inner { pub fn alpha() {} }`) the name of the wrapper is read. The key
  holds no line number, no name of the cluster and no member count: a member added to or
  removed from a cluster leaves the keys of the other members as they were, and moving a member
  does not rename the known lines. A new member is a new line (a refusal of the step); a member
  that is renamed is a new line of its file, and the old line is deleted from the baseline in
  the same commit. The key is the bare name: the exchange of copies between two `impl` blocks
  (or modules) of one file, a method of the same kind and name, in one commit is not seen by the
  step. The adapter refuses on: output that is not one JSON document; no
  `groups` or `summary.total`; a `summary.total` that differs from the number of the groups or
  is 0 (a tree with code always has clusters, so an empty report means that no directory was
  read); a `severity` other than ERROR, WARNING and INFO; a member without `file` or `line`; a
  definition line of a member of an ERROR cluster from which no name is read; and any line of
  stderr. The step needs `find-dup-defs 0.19.7` installed where the gate runs
  (`step_<name>_version = "find-dup-defs 0.19.7"`). The tool reads no settings file of its own,
  but `-D @file` (`--directive`) suppresses findings, so a project that passes such a file
  lists it in `quality_files`, and an edit of the file is a loosening knob. The tool does not
  report a file it could not parse and does not refuse a directory that does not exist when
  other directories are named: both give no clusters and no signal; and it skips, without a
  word, a directory named `build`, `dist`, `target` or `node_modules` (a whole component of a
  path, in 0.19.7: `src/build/x.rs` is not read, `src/build_x/x.rs` and `build.rs` are), and such a
  file compiles, so the build does not catch it (limitation `l-dup-defs-blind`, accepted; the
  build steps catch a syntax error only). A severity near a
  threshold (`min_sim` near 0.85, `thickness` near the `--error-thickness`) may change with an
  edit of a body unrelated to the line, and the step then asks to add or delete a line.
- **Test tiers** (decision 84): `commit_test_profile = "fast"` in `dacc.toml` names a profile of
  nextest (letters, digits, `_` and `-`, not starting with `-`), and the commit tier of the gate
  runs the tests of that profile: `cargo nextest run … --profile fast`, with every other pinned
  flag as before but without `--ignore-default-filter`, so the `default-filter` of the profile
  (in `.config/nextest.toml`) chooses the tests; the same words go to the test machine of the
  clone. Without the key the commit tier runs every test, as in 1.1. `cargo dacc gate --full`
  and so every landing (`work land`) and the records tier run every test always, and a project
  with `gate_command` does not use the key (the project command replaces the test step). The
  nightly tier has no test step of its own: the `mutants` step of this repository runs the
  nextest profile `mutants`, without the three e2e binaries. The verdict of the commit tier with the key names what the profile did not
  run: `GATE OK (…; tests: profile fast, skipped tests 0, binaries 20)`, and `tests_profile`,
  `tests_skipped` and `binaries_skipped` in JSON. Both numbers come from the log of the run:
  `skipped tests` is the `skipped` of the nextest Summary (tests left out inside a binary that
  ran), `binaries` is the count nextest prints for binaries the profile left out whole; nextest
  does not count the tests of those binaries, so their number is not named. Entering the key and
  changing the profile name are loosenings (`Dacc-Loosen`); removing the key is not. Widening the
  profile exclusion in `.config/nextest.toml` is a loosening of the gate: the file is named in
  `quality_files` of this repository. The profile `fast` of this repository leaves out the 20 binaries
  of 40 s or more of summed test time (the three e2e that build a project from scratch, the
  grants and review scenarios, the scan builds), and the profile `default` starts them first
  with `priority`; the key is set in `dacc.toml` of this repository (profile `fast`); a landing and `gate --full`
  run every test.
- **A floor on the number of passed tests** (from 1.2.0): the optional `dacc.toml` key
  `tests_floor = "1200"` is a lower bound on the number of tests the gate saw pass, taken from the
  Summary line of nextest (the same reading as the digest, `passed`). Below it the test step
  refuses and names both numbers (`tests passed 0 at floor 1200 — tests were not run or were
  removed`): a `runner` in `.cargo/config.toml` of the tree that exits with 0 and runs nothing,
  or an alias, gives a number below the floor and no longer a green step. Without the key
  there is no check, as in 1.1; the floor is a lower bound, not an exact number, so adding a test
  does not touch `dacc.toml`. It is compared on a full run of the workspace without a commit test
  profile: a landing, `gate --full` and a tree without `commit_test_profile`, on the test machine
  too (one log). The commit tier with the profile, the records tier and a project with
  `gate_command` (the project command replaces the test step, so there is no number) do not
  compare it, and the verdict says so. The step pins `--success-output=never`, so the output of a
  passing test (a line that looks like a nextest Summary) cannot inflate the number. The verdict of a full run names the number of passed tests, with the floor when it
  is set: `GATE OK (…; attacks 20; tests passed 1234, floor 1200)` (`tests_passed` and
  `tests_floor` in JSON, added fields); the tier that does not compare writes `tests floor 1200 not
  checked (commit test profile, records tier or gate_command)`. Lowering or removing the key is a loosening (`Dacc-Loosen`); entering it
  and raising it are not. What the floor does not catch is limitation `l-cargo-config-residual`.
- **Targets with `harness = false`** (from 1.2.0): nextest asks every test binary `--list
  --format terse` and reads a target with a `main` of its own that answers nothing as a binary
  without tests: it does not run it, and a target that would fail as a test gave a green step with
  0 tests. The test step now refuses before it starts nextest when a manifest of a workspace
  member declares `harness = false` (in `[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]` or
  `[[example]]`) for a target that the optional `dacc.toml` key `harness_false_targets` does not
  name. The key is a list of names separated by spaces, each a bare target name (`wal`),
  `member/target` (`engine/wal`) or `member/kind/target` (`engine/test/wal`; the kind is `lib`,
  `bin`, `test`, `bench` or `example`). Every name must match exactly one target with
  `harness = false` in the whole workspace, in any of the three forms: a name that matches two or
  more refuses, naming the name, the number and the targets, and advises the narrowest form that
  tells them apart (`member/target` for targets of different members, `member/kind/target` for
  targets of different kinds that share a name in one member (a `[[test]]` and a `[[bench]]`,
  `[lib]` and a `[[bin]]`), which cargo allows); for `[lib]` the
  name is the package name; without the key every such target refuses. The refusal names the target and the
  two ways out: teach the target to answer `--list` (libtest-mimic and criterion do) and name it
  in the key, or set `gate_command` (the project command replaces the test step, and this
  check is not run). The same check runs for the local step and the step on the test machine. A
  name in the key with no such target also refuses, so a name left behind cannot allow a target
  that comes back without a word; a manifest that mentions `harness = false` outside those
  tables (a dotted key, an inline table) refuses too, as the check does not read that form.
  Adding a name to the key is a loosening (`Dacc-Loosen`); removing one is not. A target that has
  no table in the manifest (found in `tests/` or `benches/`) has the default harness and is
  not looked at. What stays open: a named target that stays silent on `--list` is not run, and
  only `tests_floor` catches it, and only when its tests were already in the number (limitation
  `l-harness-named-silent`, accepted).
- **Sweeping the build directories** (from 1.2.0): `target/` grows without a bound, and the age of
  a file cannot be read from `atime` (the build directories are mounted `noatime`, and with `relatime`
  a second read within a day does not move it), so dacc keeps the record itself. After every build
  of its own that has JSON in a build directory — the gate steps clippy, tests, doc, msrv-check and
  journal-check (not the tests that run on the test machine) and `cargo dacc run` — it appends the
  hashes cargo names (`compiler-artifact`, the fresh units too, and `build-script-executed`) to
  `<build directory>/dacc-sweep/used.tsv` (`hash<TAB>time`), read by the same reader as the digest.
  The journal is written whatever the key says, so turning the sweep on does not start from an empty
  journal; records older than two windows are dropped (sixty days without the key). The optional
  `dacc.toml` key `sweep_keep_days = "3"` (days, a whole number from 1) turns the sweep on: at the end of
  `cargo dacc gate` (any tier, any verdict) and of `cargo dacc run`, at most once an hour per
  directory (the mark `dacc-sweep/swept`), every profile of the directories built in that
  command (a subdirectory with `.fingerprint`) loses the entries of `.fingerprint`, `deps`, `build`
  and `examples` named `<name>-<16 hex>[.<ext>]` whose hash was not used within the window; a hash
  the journal does not know goes only when the entry itself is older than the window, and a fresh
  file saves an entry whatever the journal says: the time of a unit is the later of the journal time
  and the newest file time inside the entry (for the directories `.fingerprint/<pkg>-<hash>` and
  `build/<pkg>-<hash>` the newest time inside, not the time of the directory, which cargo does not
  update), because cargo does not touch a fresh unit and a new time means a build by cargo by hand,
  an IDE or the `cargo dacc` alias, which dacc does not see; `incremental/<crate>-<13 base36>`
  goes when the newest entry inside is older than the window. cargo lays a binary and an example
  out without a hash (`debug/<name>`, `debug/examples/<name>`), so their hash is taken from the
  neighbour in `deps/` (`examples/`) that is the same file (a hard link), or, for a copy, from every
  `.fingerprint/<package>-<hash>/bin-<target>` (`example-<target>`) of the package and target the
  message names. Files of the profile root (the built binaries, the three cargo lock files), `dacc-run/`,
  `dacc-sweep/`, the step logs and the other directories are never touched. Before a profile is
  swept dacc takes a non-blocking exclusive lock on each of `.cargo-lock`, `.cargo-build-lock` and
  `.cargo-artifact-lock`: a held one skips the profile and the report names it. cargo holds its
  locks only while it builds, and the test binaries run after, before the journal is written, so
  dacc keeps its own lock, `<build directory>/dacc-sweep/use.lock` (flock): a gate step that builds
  in the directory (only the steps with JSON, the ones that write the journal; the others never
  create `dacc-sweep/`) and `cargo dacc run` hold it shared from the start of cargo until the journal is
  written, and the sweep takes it exclusively without waiting; a build that finds the sweep holding it
  says `dacc: waiting for a sweep of <dir> to finish` on stderr and waits; a directory in which another dacc
  run is building is skipped (`sweep: <dir>: skipped (dacc build in progress)`, no hour mark, so the
  next run tries again). A link is neither
  removed nor followed; the directory must be a real directory, canonical, and not the filesystem
  root, the home directory, the repository root (or a parent of them) or a directory with no profile
  (refused with the reason). Without the key nothing is removed, as in 1.1. The report is one line on
  stderr, `sweep: <dir>: removed N entries, X MB; skipped <profile> (<reason>)` or `sweep: <dir>:
  refused: <reason>`; a refused directory sets the hour mark too, so its line comes once an hour, not
  in every run, and `cargo dacc sweep` names the refusal (exit 1) instead of answering `0 directories`.
  A build directory that is a symbolic link (a `target` linked to another disk) is not swept, by
  decision (ADR-2026-086, the sixth item): the line comes once an hour. A failure of the sweep (the journal not written, an entry not removed)
  changes neither the verdict nor the exit code. `cargo dacc sweep [--dry-run] [--format json]`
  sweeps now, without the hour mark, every build directory of the project that has a journal
  (`target`, the one `cargo metadata` names, and the direct children such as `target/gate`);
  `--dry-run` only lists what would go; without the key it is refused (`sweep-off`, exit 2), and
  a refused directory gives exit 1. The key is no loosening knob: it never touches a verdict.
  Not swept — limitation `l-build-dir-sweep-scope`, accepted: the directories whose builds dacc
  does not see in JSON (the attacks, the probe, `msrv-attacks`, `msrv-probe`, `cov`, `mutants`,
  `tool`, `gate-tool`, `semver-checks`, `tmp`, the builds of `gate_command`) and the directories
  of the test machine; «used» means only the builds of dacc. Not seen even in a swept directory:
  dylib and cdylib of path packages (no hash in the file name), the `doc` entries and the units
  the `cargo dacc` alias builds without JSON in the DACC tree itself (`target/debug`): they are
  judged by the newest file time inside the entry. A build by cargo by hand, an IDE or the alias
  does not take the dacc lock, so a test binary it has built and not yet run is protected only by
  its file time. The differences from ADR-2026-086 (accepted, not rewritten) are named in the limitation.
- **The nightly tier of this repository**: `dacc.toml` of DACC itself names these nightly
  steps: `cov`, `mutants`, `mutdiff` and the reports `dupes_report` and `dup_defs_report`;
  they run by `cargo dacc gate --nightly` by hand or from the scheduler of the machine
  (nothing on the server). The first three are POSIX `sh` wrappers in `tools/nightly/`, which answer
  `--version` with the version of the tool behind them, so the pins are
  `cargo-llvm-cov 0.9.1` and `cargo-mutants 27.1.0`. There are no thresholds until a
  measurement: the steps name numbers and judge none.
  - `cov` (`tools/nightly/coverage`) runs `cargo llvm-cov nextest --workspace` and then the
    summary report (without the sources of the standard library); the last line names lines,
    functions and regions from the TOTAL row. It needs the rustup component
    `llvm-tools-preview`, which `rust-toolchain.toml` does not carry (it would reach every
    developer, and the gate runs with `RUSTUP_AUTO_INSTALL=0`): without it the step refuses
    with one line, `rustup component add llvm-tools-preview --toolchain <the channel of
    rust-toolchain.toml>`. First measurement (2026-12-14): lines 94.07% (36279 of 38568),
    functions 92.10% (4230 of 4593), regions 93.86% (60362 of 64312), 809 s at a load
    average of 42-48 on 12 cores, so the timeout of the step is 1620 s. The build goes to
    `llvm-cov-target` inside `CARGO_TARGET_DIR` (11 GB). 28 of 2980 tests fail under
    instrumentation (`dacc-derive::attack_messages`, `dacc-rules-macro::*`, three in
    `dacc-cli`): tests that run a cargo of their own inherit the `RUSTC_WRAPPER` of
    cargo-llvm-cov, and their expected compile errors come with one more error line. The
    run does not stop on them (`--ignore-run-fail`; the step fixes
    `--failure-output immediate`, so the output of a failed test comes before the Summary
    whatever `NEXTEST_FAILURE_OUTPUT` says): the count is the sum of `N failed`,
    `N timed out` and `N exec failed` of the Summary line of nextest (nextest prints them
    apart; a test killed by a signal is in `failed`), and
    the step names the tests of every unsuccessful status (`FAIL`, `TIMEOUT`, `SIGABRT` and
    any other signal, `ABORT`, `LEAK-FAIL`, `FAIL + LEAK`, `XFAIL`, which is how nextest
    prints a test it could not start; not `TIMEOUT-PASS`), saying so when the names are
    fewer than the count; the count stands in the last line, and the step does not fail on
    them. The output of cargo streams to the log as the run goes, so a step killed on its
    timeout leaves what it printed; the temporary file of the wrapper is removed on any
    exit, a signal included. A profile written by another toolchain (one file) breaks the
    merge of the report; the step drops it if the path lies under
    `$CARGO_TARGET_DIR/llvm-cov-target/` and has no `..`, counts it in the last line and
    makes the report again; any other path is not touched, the step names it and fails.
  - `mutants` (`tools/nightly/mutants 130`) runs one shard of `cargo mutants --workspace
    --test-tool nextest --sharding round-robin --shard k/130 -- --profile mutants`, where
    `k` is the days since the epoch mod 130, so a night takes 71 of the 9218 mutants and
    the whole set takes 130 nights. `n` and `k` are decimal numbers without a leading zero
    (`010` is octal for the shell and ten for cargo-mutants), `n` above zero and `k` below
    `n`; anything else is refused with 64 and the usage line before cargo runs. `date +%s`
    is not POSIX (GNU, BSD and busybox have it): a date that prints no number is refused
    in one line. The last line names the shard: `caught, missed, timeout, unviable`.
    cargo-mutants exit 0, 2 (missed mutants) and 3 (timeouts) are a measurement and the
    step passes; 1, 4 (the unmutated tree fails its tests) and any other code fail it.
    `tools/nightly/mutants diff <max>` is the other mode of the wrapper (the step `mutdiff`, below).
  - **The nextest profile `mutants`.** cargo-mutants runs every test of the package of the
    mutant, 1750 tests for `dacc-cli` (68% of the mutants), and three of them are e2e
    binaries that build a temporary project from scratch with a real cargo
    (`[patch.crates-io]`, `CARGO_TARGET_DIR` unset): `init_e2e` (313 s), `toil_landing_e2e`
    (268 s) and `tool_tree_compat_e2e` (175 s), 756 s of the suite. The profile `mutants`
    of `.config/nextest.toml` leaves exactly these three out with a `default-filter`; the
    profile `default` is not configured (the gate also passes `--ignore-default-filter`
    and clears the `NEXTEST_*` environment, so it runs the same as without the file). The
    wrapper passes the profile after `--`, which reaches `cargo nextest run` (probed with a
    fake `cargo-nextest`; `NEXTEST_PROFILE` in the environment reaches it too). **By night
    a mutant that only these e2e tests kill counts as missed.** The e2e tests run at the
    landing, in the full gate, so no change goes in unchecked by them; the nightly number
    of missed mutants is an upper bound of the real one.
  - **Time of the shard.** Measured on this machine after the test binaries of `dacc-cli`
    were merged into 24 (work `w-test-binaries-consolidate`; load average 20-33, 12 cores),
    one `dacc-cli` mutant with the profile `mutants`: the unmutated baseline took 204 s (27 s
    of build, 177 s of tests; 326 s before the merge), a caught mutant 98 s (4.5 s of build,
    93 s of tests, the run stops at the first failed test; 133 s before), a missed one costs a
    build plus the whole suite, about 182 s (a count, not a measurement), a mutant that
    loops costs up to the automatic timeout of cargo-mutants (885 s with this baseline, five
    times its tests; 1255 s with the old one), a mutant of the small crates 1-2 s (the earlier
    measurement; `dacc-scan` has slower tests, taken as 150 s each). Shard 0 of 130 (`cargo mutants --list --workspace --sharding
    round-robin --shard 0/130`) holds 71 mutants: 49 in `dacc-cli`, 11 in `dacc-rules`, 5 in
    `dacc-scan`, 2 in `dacc-journal`, 2 in `dacc-work`, 1 in `dacc` and 1 in `dacc-core`. At
    the first numbers of the shard 0/4000 (caught 2, missed 1) a third are missed, so a
    `dacc-cli` mutant costs 2/3 x 98 s + 1/3 x 182 s, about 126 s: 49 x 126 s + 204 s + 5 x
    150 s of `dacc-scan` + 22 small is about 7 200 s (2.0 h). The worst case, every
    `dacc-cli` mutant missed, is 49 x 182 s + 204 s + 750 s + 20 s = 9 900 s (2.8 h); with 5
    of the 49 looping to the timeout and 44 missed it is 5 x 885 s + 44 x 182 s + 204 s + 750 s
    + 20 s = 13 400 s (3.7 h). The timeout
    of the step is 21 600 s (6 h) and holds in all three cases. This replaces the earlier
    estimate of 6 600 s for the shard (a baseline of 322 s and 265 s per missed mutant) and
    the 458 s per mutant that the gate measured before the profile (shard 0/4000 at load
    average 42-47), which gave about 22 600 s for 130 shards and was above the timeout.
  - **`mutdiff`: the mutants of the diff of the day.** The step `mutdiff`
    (`tools/nightly/mutants diff 80`; work `w-mutants-in-diff`, from 1.2.0) is added to the
    shard, not put in its place: the shard checks the whole tree over 130 nights, the diff
    checks the lines of the day on the night of the day. The base is the last commit of the
    first-parent line of `HEAD` older than 24 h (`git rev-list -1 --first-parent --before="24
    hours ago" HEAD`; a history younger than that has no such commit, and the base is the
    empty tree: everything is the change of the day); the diff `git diff <base> HEAD --
    '*.rs'` is kept as `diff-of-the-day.diff` and `cargo mutants
    --workspace --list --in-diff <the diff>` counts its mutants (the list stays as
    `diff-of-the-day.mutants`, and the list of the last night is removed first). An empty diff is exit 0 and
    the line `mutants: diff of the day is empty`; a diff without mutants (only tests,
    comments, other files) is exit 0 and `diff of the day has no mutants`. More mutants than
    `<max>` are cut to the round-robin shard `0/ceil(count/max)`, which is the same mutants
    on every run of one diff and at most `<max>`; fewer run whole. The environment, the
    profile `mutants` and the exit codes 0, 2 and 3 are the shard's. The result goes to the
    directory `diff` of the result directory: cargo-mutants moves a `mutants.out` that exists
    to `mutants.out.old`, so with one directory the diff would push the result of the shard
    of the same night out; the shard's `mutants.out` stays in the result directory itself.
    The last line is the shard's too: the mutants of the diff, the number taken, then `caught, missed,
    timeout, unviable`. `<max>` is a decimal number without a leading zero, above zero;
    anything else is refused with 64 and the usage line before git and cargo run. The step
    needs the tree to be a git tree with its history (the gate runs it in the tree it
    checks); a night that did not run (the machine was off) does not mutate its day: the
    next night takes the last 24 h only. `<max>` is 80 by this count: the diffs of the last
    five nights of the history hold 243, 289 and 449 mutants (231 of the first in
    `dacc-cli`, 281 of the 449 in `dacc-scan`; the other two nights had no change in
    `*.rs`), and 80 mutants cost 80 x 126 s + 204 s = 10 300 s (2.9 h) in `dacc-cli`, 80 x
    150 s + 204 s = 12 200 s (3.4 h) in `dacc-scan`, and 11 500 s (3.2 h) in the mix of the
    449. The ceiling is the 6 h timeout (21 600 s). With every `dacc-cli` mutant missed the
    step costs 80 x 182 s + 204 s = 14 800 s; each looping mutant costs 885 s instead of
    182 s (703 s more), so 8 of 80 looping (10%, as in the model of the shard) cost 8 x 885 s
    + 72 x 182 s + 204 s = 20 400 s and still fit, and **10 or more of 80 looping (21 800 s)
    kill the step on the timeout**, with no numbers of the night. An explicit `--timeout`
    of cargo-mutants is not set: the automatic one (five times the tests of the baseline) is
    the one the model uses. The ladder `land` was measured and refused (ADR-2026-084): 55 to 305
    mutants in the diff of a work are 1.6-12 h per landing against the 151 s of the full gate.
  - **The night as a whole.** The extra steps of the nightly tier run one after another,
    in the order of `extra_steps` of `dacc.toml` filtered by the tier (`cov`, `mutants`,
    `dupes_report`, `dup_defs_report`, `mutdiff`; the reports are short, not measured here),
    and the first step that fails stops the gate, so the steps after it do not run that night.
    The night is the sum of the steps: `cov` 809 s (measured at load average 42-48)
    + the shard about 7 200 s + `mutdiff` 10 300-12 200 s is 18 300-20 200 s (5.1-5.6 h) on
    an ordinary night. The worst night before the timeouts take effect is `cov` 1 620 s +
    the shard with loops 13 400 s + `mutdiff` with 8 loops 20 400 s = 35 400 s (9.8 h), and
    the sum of the three timeouts, 1 620 + 21 600 + 21 600 s, is 44 800 s (12.4 h). The
    project fixes no window of the night: the scheduler of the machine does, and it has to
    be at least the sum of an ordinary night.
  - **The mutants never build into the build directory of the gate.** The gate sets
    `CARGO_TARGET_DIR` to its own directory; the wrapper unsets it, so cargo-mutants builds
    each mutant in its own copy of the tree, under `TMPDIR`. Probed with a one-shard run
    (10 mutants) and `CARGO_TARGET_DIR` set to an empty directory: through the wrapper it
    stayed empty, while `cargo mutants` called directly with the same variable put 246 MB
    there. The result of mutants (`mutants.out`) goes to `$DACC_NIGHTLY_OUT`, by default
    `$CARGO_TARGET_DIR/nightly-mutants` (the value is read before the unset, so one tree
    has one result directory and two trees do not share one), and to
    `target/nightly-mutants` of the tree when the variable is not set; never to a shared
    place of `/tmp`. The coverage step keeps the variable: `cargo llvm-cov` builds into
    `llvm-cov-target` inside it.
  - **The wrappers and the loosening.** `dacc.toml` pins the command and the version of
    each step, and a change of the keys is a loosening. What the wrappers do with the
    exit codes (`0 | 2 | 3` of mutants), `--ignore-run-fail` and the count of failed tests
    lives in the scripts: the scripts of the steps (`tools/nightly/coverage`,
    `tools/nightly/mutants`) are in `quality_files` of `dacc.toml` and are protected like the
    keys, so a change of a wrapper is a loosening too.
- **Rules protection** (decision 82, "First" and "Fourth"; decision 84; work
  `w-rules-protection`): an edit of a file of quality rules cannot be told from a tightening
  by its text, so every edit is a loosening. The commit-msg hook (and `msg-check --range`, the
  gate and the landing, which judge the same pairs of states) refuses it as `loosening-unstated`
  without a `Dacc-Loosen: <reason>` trailer, and `work land` refuses it with `loosen-denied`
  to a profile without the loosen right. Protected: `clippy.toml`, `.clippy.toml`,
  `deny.toml`, `rustqual.toml`, `dupes.toml` and `.dupes-ignore.toml` (the files of `cargo-dupes`: they
  switch its check off) in any directory, `.cargo/config.toml` and the old name
  `.cargo/config` under any directory (the last two path components), every file named in the
  key `quality_files` of `dacc.toml` (it adds to that list; an element without a `/` is a
  file name in any directory, an element with a `/` is a path from the root: the path itself
  and everything under it, so a directory protects its files; an element with a trailing
  `/` is a directory from the root and protects only what is under it, `ci/` and `ci`
  being different elements; an element that is absolute, has a `.` or `..` component or is empty is a settings
  error naming the key and the element; `quality_files = ".config/nextest.toml
  tools/nightly"`), and
  the lint tables of every `Cargo.toml` (`[lints]`, `[lints.*]`, `[workspace.lints]`,
  `[workspace.lints.*]` and dotted keys `lints.*`, `workspace.lints.*`), compared by their
  code lines: comments, blank lines and indents do not count, and `[workspace.dependencies]`
  and the rest of a manifest are free. A file named in `quality_baselines` (a list of accepted
  violations) may only shrink: deleted and reordered lines are free, an added line or a line
  repeated more often is a knob. Narrowing either key (an element removed, the key removed)
  is a knob; adding an element or the first declaration is free. The knobs read
  `quality file changed: <path>`, `lints table changed: <path>`,
  `lints table missing: <path>`, `quality baseline grew: <path>`,
  `quality_files narrowed: <element>` and `quality_baselines narrowed: <element>`.
  A new package manifest (no such file in the parent, a `[package]` table in its code) without
  any lint table is the knob `lints table missing: <path>`: the package does not inherit the
  workspace lints; a rename counts by the new path, a virtual workspace root without
  `[package]` and an edit of an existing manifest outside the lint tables are free, and a
  new manifest with `[lints]` is `lints table changed`. A deleted protected file is judged too
  (a manifest deleted with its lint tables is a `lints table changed` knob), and a move such as `git mv clippy.toml sub/clippy.toml` is a
  deletion at the old path and a new file at the new one: a knob at both paths. A narrowing
  stays a knob even when another element still covers the removed one.
  A path protected by either side of the comparison counts, so adding a file to the key and
  editing it in one commit is a knob. A merge that edits a protected file when it resolves a
  conflict is judged against the automatic merge of its parents like any other knob. The
  hook is `commit-msg`: the pre-commit hook does not judge loosenings. A tool older than
  1.2.0 does not read a `dacc.toml` with these keys (unknown key); the record `upgrade!`
  `u-1-2-0-quality-files` says so.
- **The rules entry for any runner**: `cargo dacc rules` judges the shape rules of every
  workspace member by the same code as the gate step `rules`, without a build and
  without the other steps. It prints the full list of violations by member, ends with
  `RULES OK (N members checked)` or `RULES REFUSED: <reason> [<code>]`, and exits with
  0 or 1; a stale snapshot or projection is refused with the codes of the gate, never
  reported as clean. Graph measures (`BannedEdges`, `LintsInherited`, `Acyclic`,
  `BuildScripts`) are judged when the registry compiles, not by this command, and the
  output says so. With `--format json` the last line is a `dacc-outcome` whose
  `data.rules` carries the list.
- **Everything generated in one call**: `cargo dacc emit all` regenerates what `commit`
  and `work done` regenerate before they stage paths, with the same generators and no
  second list: `AGENTS.md`, the workspace snapshot, the rule projections, the
  upgrade-notes blocks of `CHANGELOG.md`, then the `regen_command` of `dacc.toml`. It names
  each changed file (`regenerated: <path>`, and `changed` in the JSON outcome) and the
  number of generated files that were already fresh (`emit all: 5 changed, 2 unchanged`;
  of `regen_command` only the files it touched are named). `AGENTS.md` is created when it
  is missing; the snapshot, `dacc.rules` and a `CHANGELOG.md` without a marked block are not
  created, the answer names each, and `emit workspace` or `emit rules` creates the first
  two. Unlike in `commit`, where the gate judges, a failing step is a refusal with the code
  `regen-failed`: `emit all` runs every step, keeps what it wrote, and names each failed step
  and its cause. `emit all --check` writes nothing: it compares `AGENTS.md`, the snapshot,
  the projections and `CHANGELOG.md` with the same functions as the gate steps, names every
  stale file at once with the code of the first, and does not run `regen_command`, because a
  foreign command may write files; the answer says so.
- **A tool newer than the tree**: the tool works with a tree whose `dacc-work` pin in
  `Cargo.lock` is older than the tool, of the same major and not below 1.1 (a pin newer than the
  tool, of another major or below 1.1 is refused with `tool-version-drift`, as before; `commit`, `work done` and every kind of `emit`, `--check` included, check it before they write anything). The
  generated files of such a tree (`AGENTS.md`, the workspace snapshot, the rule projections, the
  upgrade-notes blocks) are read by the pinned build, and their form may change between
  releases, so the tool leaves them alone: `commit` and `work done` do not regenerate them
  (`regen_command` still runs) and say so in one line, the gate names the steps `directives`,
  `workspace`, `rules projections` and `changelog` as not run, `status` shows a `generated:`
  line instead of calling them stale, and `emit` refuses with `generated-by-pin` (`emit
  --check` answers that it does not judge, with exit code 0). Raise the pin to hand them to the
  tool again.
- **The upgrade steps come with the tool**: `cargo dacc upgrade [[<from>] <to>]` answers
  with the steps of DACC between two releases (`from` exclusive, `to` inclusive; one word
  is the exact release) from records compiled into the tool, so it needs no registry, no
  `dacc.toml`, no journal and no matching version, and works in a project tree without any
  DACC registry and in a directory outside any repository. The records that need an
  action come first with their `how` text, the rest one line each, within the 8 KB ceiling
  (`--full` lifts it); `cargo dacc show <id>` reads any of them, with a `source:` line that
  says it was shipped with the tool (a record of the tree's own registry with the same id
  wins). Without words the range runs from the `dacc-work` pin of the tree's `Cargo.lock`
  to the version of the tool; with no pin, a pin equal to the tool or a pin newer than it
  the answer has no steps and says which versions it compared (exit code 0), and an empty
  selection of an explicit range names the range and the tool, for instance when the
  requested release is newer than the tool. `--registry` reads `<doc>/upgrade` of the
  tree instead, the project's own `upgrade!` records for its consumers (all of them without
  words); an empty directory says so and points to the command without the flag. In JSON
  `data.upgrade` names the `source` (`shipped` or `registry`) and the `note` of an empty
  answer. The shipped file `crates/dacc-cli/upgrade-steps.txt` is generated from
  `doc/upgrade` by the `export` binary of the registry crate together with the site (the
  `regen_command` of the tree rewrites it and `commit` takes it into the commit without it
  being named), and a test of that crate fails when a record changed and the file did not.
  The file is not among the `derived_paths`, since it goes into the binary, so a commit that
  changes an upgrade record and the file takes the commit tier, not the records tier.
- **The ceiling of an answer**: `show`, `refs`, `find`, `brief`, `where`, `digest` and
  `run` answer with at most 8192 bytes (bytes, not characters: Cyrillic costs two), in text
  and in JSON — for `digest` and `run` the whole outcome, the `log:` line and the verdict
  included. The result of a tool lives in the context of an agent for hundreds of turns, so
  the ceiling matters, not the average. A cut answer says so. In text the last line before
  the verdict (or the last line) is `shown X of Y …` with the way to the rest: `show` cuts a
  long record at a line and names the dropped lines (`cargo dacc show <id> --full`), `find`
  asks for a narrower query, `digest` and `run` name the log (`cargo dacc digest <log>
  --full`); in JSON the fields `shown`, `total` and `truncated` stand where `ls` has them
  (the `dacc-digest` object gains exactly these three and no other field; `where --format
  xml` gains `<truncated shown="" total=""/>`). The JSON is always well-formed and
  `shown` plus what was dropped is `total`: the cut goes between items, never inside a
  line or a multibyte character. `--full` lifts the ceiling of `show`, `refs`, `find`,
  `brief`, `where` and `digest`; it is for an explicit request, not a habit, and the
  commands with a ceiling of their own (`map`, `ls`, `state`) refuse it as an unknown
  argument. `run` has no `--full`: it refuses the flag before the first `--` with `run-arg-refused`
  (exit 2) and names `cargo dacc digest <log> --full`, which reads the log it kept whole.
- **The digest reader**: `cargo dacc digest <file|directory>` reads an existing cargo
  log — a saved `--message-format=json` or `--message-format=short` run, the output of
  `cargo test` or `cargo nextest run`, a gate step log, a CI log — and runs
  nothing. It answers with the structural digest: each distinct error once with its
  code and head, repeats and derivatives by count, warnings by code,
  failed tests by name with the panic place and the first lines of the message,
  passed tests by count — and no word about tests when the log names none (a build
  log never says `passed 0`). Messages with the same code and text are one entry whatever their place: a count and the
  first three different places on one line, `error[E0425] … (×6, at a.rs:142:40,
  a.rs:143:40, a.rs:144:40, +3 more)` (with two or three places all are named; a single
  message keeps its line `error[E0308] src/lib.rs:5 mismatched types`); on a log of 583
  errors that is 79 lines, not 583. An answer that names fewer places than a message
  repeats says so on the line before the verdict even when nothing is cut (`places: … every
  place: cargo dacc digest <log> --full`), and `--full` names every place in the text and
  gives one record per place in the JSON (the same six fields, `count` is the repeats at
  that place); without it the JSON record is folded, with the first place and `count`. When the answer is cut, errors stay before
  failed tests and failed tests before warnings, the earliest (the root cause) first, and
  the cut line names the exact number of errors and failed tests of the whole log. A derivative (`could not compile`, `test failed, to rerun`)
  folds into the count only while the log names a root cause; with none — a trimmed
  log, a test binary killed by a signal — it is itself reported as the error. A libtest
  run that ends without its `test result:` summary is an error of its own, a summary that
  counts `N failed` names the failure even when the log shows no `FAILED` line (`--nocapture`),
  and `build-finished` with `success:false` is a failed build. The
  `source:` line and the exact suppressed count are always named; a digest without
  them would be silent truncation. The verdict line is
  `DIGEST OK` or `DIGEST FAILED: <summary>`, the exit code is 0 or 1, and with
  `--format json` the last line is a `dacc-outcome` whose `data.digest` carries the
  same data as a `dacc-digest` object. A non-empty log with no recognized structure
  is refused with `DIGEST NOT UNDERSTOOD` (exit 2, code `digest-not-understood`),
  never read as clean; the guard judges every file of a directory, not their sum, and
  when a failure is already named the unread files are listed (`not understood:`, and
  `unread` in the JSON). A log with no non-blank line is empty and reads as clean — a
  successful `cargo build -q` prints nothing. The short format puts the head and the
  span on one line (`src/a.rs:10:5: error[E0425]: …`), and the digest names the same
  code, file, line and text; the line counts only outside the output of a test, like
  every other diagnostic head. In the output of `cargo nextest run` each failed test is
  named once (nextest repeats it in the final summary and in every retry) by
  `binary test`, with the first panic place and message of its last attempt; an
  outcome without a panic — `TIMEOUT`, `SIGKILL`, `SIGSEGV`, `SIGABRT`, an exit code —
  is named by its cause, and a failure that the `Summary` line counts but the log does
  not name stays as `(not named in the log)`. Passed and skipped tests come from the
  `Summary` line, so the quiet profile (no `PASS` lines) reads like the default one;
  skipped tests are `skipped` in the text (`passed 0, skipped 740`; libtest keeps `ignored`,
  and a log with both prints both) and land in the JSON field `ignored` (nextest does
  not tell ignored from filtered out); they are not tests that ran. The output of the tests inside a nextest run is not
  judged, and a nextest run without its `Summary` line is an error. The boundaries
  are named: with `--no-capture` a panic is printed before the status line, so the
  test is named without a place; with `--no-output-indent` an `error: …` line of a
  test inside the final summary looks like nextest's own. When a gate step that runs rustc fails,
  the gate shows the same digest (those steps write `--message-format=json` logs); a log
  without cargo structure, such as `cargo fmt --check`, keeps the window of error lines
  and the tail. The reader is line-based and names its
  limits: a test that prints JSON or `error[…]` lines into an ordinary log looks like the
  compiler; inside a libtest run every diagnostic is test output, and so is whatever the
  test started with inherited stdio (a child cargo and its own run), which means a
  foreign process writing into the same log during a run is not judged. ANSI colours, progress-bar
  repaints and CI time prefixes are stripped before parsing. Works in any cargo tree, with no registry.
- **The runner**: `cargo dacc run <test|clippy|check|build|doc|nextest> [cargo args]` starts
  cargo in one call, without a shell, with `--message-format=json` right after the verb,
  so `cargo dacc run clippy --all-targets -- -D warnings` reaches clippy as written.
  The verb `nextest` is `cargo nextest run --cargo-message-format=json` and nothing else:
  a word after it is a test-name filter, never another nextest subcommand, and without
  `cargo-nextest` installed it is refused with `run-nextest-missing` (exit 2, the fix
  line names `cargo install --locked cargo-nextest`).
  The full output (stdout and stderr) goes to `<target directory>/dacc-run/<verb>-<ms>-<pid>.log`
  — the target directory is named by `cargo metadata`, so a project's `build.target-dir`
  and the `CARGO_TARGET_DIR` of the environment are honoured — and the directory keeps the
  twenty newest logs of that name form. The first line is `log: <path>`, printed before cargo
  starts, so a run killed by a client timeout or sent to the background still has a named
  log (with `--format json` that line goes to stderr and the last line of stdout stays the
  outcome). The answer is the digest of a failed gate step, capped as the digest command is (the
  `log:` line and the verdict count against the ceiling), the `source:` line with the log
  path, the passed and ignored or skipped counts for `test` and `nextest` only, and the verdict `RUN OK <verb>` or
  `RUN FAILED <verb> (cargo code N)`. A test run in which no test ran (`--no-run`, a filter
  that matches nothing, `-- --list`, nextest with everything skipped) prints `no test ran`
  instead of the counts, and `data.tests_ran` of the JSON says the same; the exit code
  stays cargo's. When cargo failed
  and the digest names nothing (a manifest error, an argument cargo does not know) the
  last lines of the log are shown. Cargo decides the exit code: 0 on success, 1 on a failure
  or a death by a signal, 2 on a refusal. A verb outside the list, and the arguments
  `--config`, `-Z`, `--message-format`, `--fix` (it rewrites the sources of the tree) and
  `--open` (it starts a browser) before the first `--`, are refused with a code; for
  `nextest` also `--cargo-message-format` (the runner fixes it), `--config-file` and
  `--tool-config-file` (nextest configuration from outside the tree, whose scripts start
  programs), `--archive-file`, `--binaries-metadata` and `--cargo-metadata` (test binaries
  not built from the tree by this run), `--debugger` and `--tracer` (a program of the caller
  around the test); what follows `--` reaches the test binary, clippy or nextest as written. With `--format json` the last line
  is a `dacc-outcome` whose `data` holds `verb`, `cargo_code`, `log`, `tests_ran` (the `test`
  and `nextest` verbs only) and the same `dacc-digest` object. It works in any cargo tree with no registry
  and no git, writes nothing to the registry or the journal, and is no proof for a landing:
  the gate stays the gate. The boundaries are named: permission for the `cargo dacc run`
  prefix is no stronger than permission for `cargo test` — a run executes the code of the
  tree; and inside the DACC tree itself the alias builds the tool first, so a compile error
  in `dacc-cli` or its dependencies is answered by that build — raw rustc output, code 101,
  no log and no digest. A project that has the tool installed does not have this boundary.
  (From 1.2.0) After the build a run appends the hashes cargo named to the usage journal of its
  build directory and, with the key `sweep_keep_days`, sweeps that directory at most once an
  hour (see the sweep below): a failure of the sweep is a line on stderr, the exit code stays
  cargo's. With `--manifest-path` of another project the run sweeps the build directory of
  that project, by the window of the `dacc.toml` of the current tree.
- **The work log**: the `work` and `slice` commands record events and commit them. A
  commit that only changes the log reuses the gate result for the same tree. The proof
  of a records-tier commit is kept in its own file (`dacc-proofs/records/<hash>`, beside
  the ordinary `dacc-proofs/<hash>`), so an older `cargo-dacc` in another working copy
  of the same repository does not see it at all; only a records-tier commit of that tree
  reads it. A landing, a commit with `--commit-tier` and a commit of the commit tier run
  their own tier for real, and `work land` records an ordinary proof after its full
  tier, as `work done` does.
- **No external dependencies**: the git hook builds the tool, and the build does not
  pull in a crate graph.

The registry layout, the commit-message rules, and your project's own check commands
are configured by a `dacc.toml` file at the repository root. Without it, DACC's
defaults apply: `doc/` for the registry and `.githooks/` for the hooks.

```bash
cargo install --locked --git https://github.com/anishukserg/dacc dacc-cli
```

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).
