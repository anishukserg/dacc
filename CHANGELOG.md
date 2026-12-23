# Changelog

## 1.2.0 — 2026-12-23

- CI on GitHub is removed (decision 83): the checks run at compile time, the commit,
  `work land` and, before a push, `cargo dacc push-check`; the pre-push hook only reads
  the verdicts of `push-check`. The nightly tier (coverage, mutations) is built:
  `cargo dacc gate --nightly` runs it, by hand or from the scheduler of the machine
  (`dacc.toml` steps `cov` and `mutants`, wrappers in `tools/nightly/`, tool versions
  pinned). There are no thresholds until the first measurement; coverage needs the
  rustup component `llvm-tools-preview`, which `rust-toolchain.toml` does not carry. A project that wants a server check calls,
  in a runner of its own, `cargo dacc gate --full`,
  `cargo dacc msg-check --range <before>..<after>` and
  `cargo dacc gate --journal-only --base <before> --at <after>`.
- The nightly tier gets the step `mutdiff` (work `w-mutants-in-diff`, ADR-2026-084):
  `tools/nightly/mutants diff <max>` runs the mutants of the lines changed since the last
  commit of the first-parent line older than 24 h (`cargo mutants --in-diff`), at most
  `<max>` of them (a deterministic round-robin sample when the diff holds more), with the
  environment, the nextest profile `mutants` and the exit codes of the shard; an empty diff
  is exit 0. It is added to the shard of the whole tree, not put in its place. The project
  of this repository takes 80 mutants a night, about 3 h. A step on the `land` tier was
  measured and refused: 1.6-12 h a landing. Nothing changes for a project that does not
  list the step.
- `cargo dacc hook pre-push` only reads the verdicts of `cargo dacc push-check` now:
  run `push-check` before every push.

- Test tiers (decision 84): the optional `dacc.toml` key `commit_test_profile` names a nextest
  profile, and the commit tier of the gate runs the tests of that profile
  (`--profile <name>` instead of `--ignore-default-filter`, on the test machine too); without
  the key the commit tier runs every test, as in 1.1. `gate --full`, a landing, the records
  tier and a project with `gate_command` always run every test. The verdict of the commit
  tier with the key names what the profile did not run (`tests: profile fast, skipped tests N,
  binaries M`; `tests_profile`, `tests_skipped`, `binaries_skipped` in JSON). Entering the key
  and changing the profile name are loosenings (`Dacc-Loosen`). `.config/nextest.toml` of this
  repository gains the profile `fast` and the start order of the heavy test binaries; the key
  is set in its `dacc.toml` (profile `fast`; a landing and `gate --full` run every test).

- A floor on the number of passed tests (work `w-gate-tests-floor`): the optional `dacc.toml`
  key `tests_floor` is a lower bound on the number of tests in the nextest Summary of a full
  run (a landing, `gate --full`, a tree without `commit_test_profile`; on the test machine too).
  Below it the test step refuses and names the number and the floor, so a `runner` or an alias
  in `.cargo/config.toml` of the tree that runs no test no longer gives a green step
  (limitation `l-cargo-config-substitutes`, resolved). Without the key nothing is checked, as
  in 1.1. The verdict of a full run names the number of passed tests (`tests passed N`, with
  `, floor F` when the key is set; `tests_passed` and `tests_floor` in JSON); the commit tier
  with a profile, the records tier and a project with `gate_command` do not compare the floor,
  and the verdict says so (`tests floor F not checked (commit test profile, records tier or
  gate_command)`); the step also pins `--success-output=never`, so the output of a passing test
  cannot inflate the number. Lowering or removing the key is a loosening
  (`Dacc-Loosen`), entering and raising it are not. What stays open (aliases of `fmt`, `clippy`
  and `deny`, a tree that prints a summary of its own, a floor lowered in a tree without
  history, the commit tier with a profile) is limitation `l-cargo-config-residual`, accepted.

- Targets with `harness = false` (work `w-nextest-harness-silent`): a target with a `main` of its
  own that answers nothing to `--list` is read by nextest as a binary without tests and is not
  run, so a target that would fail as a test gave a green test step (limitation
  `l-nextest-harness-silent`, resolved). The test step now refuses, naming the target, when a
  workspace member declares `harness = false` for a target that the new optional `dacc.toml` key
  `harness_false_targets` does not name (`target`, `member/target` or `member/kind/target`, names
  separated by spaces; a name must match exactly one target with `harness = false` in the
  workspace: a name of two or more targets refuses, naming them, and asks for the narrowest
  form that tells them apart); the ways
  out are to teach the target to answer `--list` (libtest-mimic and criterion do) and name it in
  the key, or to set `gate_command`. A name in the key with no such target refuses as well, and a
  manifest that writes `harness = false` outside a target table (a dotted key, an inline table) is
  refused, as the check does not read it. The check runs for the local step and the step on the
  test machine. Adding a name to the key is a loosening (`Dacc-Loosen`), removing one is not. A
  named target that stays silent is not run: the floor `tests_floor` catches it only if its tests
  were already in the number (limitation `l-harness-named-silent`, accepted). A tree of DACC has
  no such target.

- Test scenario directories (work `w-tests-temp-leak`): directories of failed and killed test
  runs piled up in the system temp, and some tests never removed theirs. One guard now owns every
  scenario directory `dacc-<name>-<pid>`: it removes the directory when the test passes, keeps it
  after a panic for inspection, and, on Linux, removes the directories of the same name left by
  dead pids when it makes a new one; integration tests put theirs under the build directory
  (`CARGO_TARGET_TMPDIR`). The tool does not change; `dacc-core` gains a hidden, non-default
  feature `test-helpers` used only by the tests of the workspace.

- Sweeping the build directories (work `w-build-dir-sweep`, ADR-2026-086): dacc keeps a usage
  journal `<build directory>/dacc-sweep/used.tsv` from the JSON of its own builds (the gate steps
  with `--message-format=json` and `cargo dacc run`; the units cargo names in `compiler-artifact`,
  fresh ones too, and `build-script-executed`), always. The optional `dacc.toml` key
  `sweep_keep_days = "<days>"` turns the sweep on: at the end of `cargo dacc gate` and
  `cargo dacc run`, at most once an hour per directory, the entries of each profile
  (`.fingerprint`, `deps`, `build`, `examples`; `incremental` by time) whose hash was not used
  within the window are removed. A hash the journal does not know goes only when the entry is
  older than the window; a profile with a held cargo lock is skipped; a link, the filesystem
  root, the home directory and the repository root are never swept. A failure of the sweep
  prints one line on stderr and changes neither the verdict nor the exit code. The new command
  `cargo dacc sweep [--dry-run] [--format json]` sweeps the build directories of the project
  now. Without the key nothing is removed, as in 1.1. Not swept (limitation
  `l-build-dir-sweep-scope`, accepted): the attacks, the probe, coverage, mutations, the tool
  builds, `tmp` and the test machine. In the DACC tree the key is `3`.

- In the DACC tree `clippy-driver` wraps the builds of the workspace members and of the
  cargo projects under the tree (`[build] rustc-workspace-wrapper` in
  `.cargo/config.toml`), by a measurement (decision 82): the median ratios with the
  wrapper to without are 1.11 for `cargo check` after an edit of one file, 1.31 for a cold
  `cargo check --workspace --all-targets --locked`, 0.98 for the full test run and 1.05
  for a test rebuild after an edit, all under the threshold 1.5; the 0.98 is a run on a
  warm build and hardly feels the wrapper. The clippy lints at `deny` now break plain
  `check`, `build` and `test` too; clippy stays one step of the gate. The tool is built
  from the working tree under the wrapper, so a clippy violation in an uncommitted edit
  blocks `cargo dacc` and the pre-commit hook for everyone who works in that tree (the
  gate is not bypassed); `tools/agent` takes the already built binary for `run`. The
  nightly mutation tier runs without the wrapper, and so do the nested cargo of the test
  helpers in dacc-scan, dacc-rules-macro and dacc-derive; the fixtures of the dacc-cli
  tests still go under the wrapper when the build directory is inside the tree.

- The gate runs the extra steps of a project (decision 82): `dacc.toml` names them with
  the flat keys `extra_steps` and `step_<name>_command|tier|timeout|version`, and a step
  of the tier `commit` or `land` runs after the built-in steps, a step of the tier
  `nightly` only with the new flag `cargo dacc gate --nightly`. The verdict names them
  beside the built-in count (`GATE OK (16 of 16; extra 1 of 1; attacks 20)`); a step
  that outlives its timeout is killed with its process group; every edit of the keys of the
  steps is a loosening (`Dacc-Loosen`): an added step, a tier, a timeout, a version pin, a
  command or the order of the list, tightening included, as text does not tell the two apart.
  A pinned version must end at the pin (`0.2.10` is not `0.2.1`), a step gets the build
  environment of the gate, a killed gate takes the process group of its step with it, and
  quotes in a step command are refused.

- A baseline step (decision 82, work `w-gate-baseline`): the key `step_<name>_baseline` names
  a file of the tree with lines `key<TAB>description`, and the gate compares the stdout of the
  extra step with it by key once the step itself passed. A new key refuses the step; a key
  gone from the output refuses only a full run (`gate --full`, a landing) and is deleted by
  the same commit; the hook tier and a nightly run refuse new keys only. A line without a
  TAB, a repeated key in the baseline and a missing file refuse with the place. The gate does
  not write the baseline and the baseline only shrinks: a line added to the file (by the
  settings of the parent) and a removed or changed key `step_<name>_baseline` are
  loosenings (`Dacc-Loosen`); deleting lines and entering the key are free. The step keeps
  stdout in `extra-<name>.out` and stderr in `extra-<name>.log`; the gate reads that stdout
  from its own descriptor, so a step that deletes the file or the build directory hides
  nothing and an unreadable stdout refuses. The answer on a baseline step opens with the
  refusal of the baseline (the `ok` line comes only after the comparison) and stays within
  the 8 KB limit of a step answer.

- A built-in adapter of a baseline step (decision 82, work `w-transitive-deps-baseline`): the
  key `step_<name>_adapter = "cargo-metadata"` reads the stdout of the step as the JSON of
  `cargo metadata --format-version 1 --locked --offline` and turns it into the lines of the
  baseline, `name:source<TAB>transitive` (`autocfg:registry<TAB>transitive`), one for each
  transitive third-party dependency: a package that is not a member of the workspace and not
  a direct dependency (of any kind) of a member. The source is `registry`, `git` or `path` and
  is a part of the key: a changed source of a known package is a new line (a refusal) and the
  old one is gone (a refusal of a full run), two sources of one name are two lines, two
  versions of one source are one line; a new version of a known name does not refuse. The
  lines are sorted by key; the comparison with the baseline file is the one of the baseline
  step. The key needs `step_<name>_baseline`; an unknown value, metadata that cannot be read
  and metadata without the dependency graph (`cargo metadata --no-deps`: `resolve` is `null`)
  refuse. A removed or changed adapter is a
  loosening (`extra step `a` adapter removed (cargo-metadata)`, `… adapter changed (<old> →
  <new>)`: an adapter that prints nothing would take the check off in the commit tier);
  entering the key is free.
  A second adapter, `cargo-dupes` (decision 82, work `w-gate-dupes`), reads the output of
  `cargo dupes -p . --format json --min-lines 5` (two or three JSON documents in a row: the
  counters, the exact groups, the near groups) together with the stderr of the step, which
  the gate now passes to the adapter (the journal of a baseline step holds stderr only; no
  second run). It reads the body of each member of an exact group from the tree (the lines
  `line_start..=line_end`, taking the text between the first `{` and the last `}`, so the
  signature and a tail after the last `}` such as `;` or `)` are cut; comments cut, whitespace
  removed), drops members whose body has fewer than five non-empty lines, and a subgroup is
  members of one fingerprint with an equal body, two or more; members whose text differs give
  no line. The line is `<fingerprint>|<file>|<name>` with the description `group of N: …`
  (a closure is named `closure`, so the line number does not change the key). A line of
  stderr that begins with `Warning:` once trimmed refuses the step even with the exit code 0,
  and the refusal quotes that line, as does output
  that is not the two or three documents, has text after them or whose count
  `exact_duplicate_groups` differs from the length of the groups: an unread file would be
  zero duplicates out of blindness. The step needs `cargo-dupes 0.2.1` (pin it with
  `step_<name>_version`) where the gate runs. A changed adapter (`cargo-metadata →
  cargo-dupes`) is the loosening above.
  A third adapter, `rustqual-cycles` (decision 82, work `w-gate-cycles`), reads the output of
  the script `tools/gate/cycles`, which runs `rustqual --json --no-fail --config /dev/null` on
  each member of the workspace snapshot `doc/workspace.tsv`, on the directory of the root file
  of the member (the third column: `src/lib.rs` is `<member>/src`, `lib.rs` is `<member>`), not
  from the root of the tree: from there rustqual would blend the crates into one module graph;
  it prints one document
  `{"member":"<name>","report":<the output of rustqual>}` per member. The line is
  `<member>::<module>` for each module of each cycle (`coupling.cycles` of the report) with the
  description `cycle of N: a, b, c, and K more` (the cycle sorted). A cycle here is a cycle of
  the edges `use crate::<module>…` at the top level of a file, as rustqual 1.8.3 builds them: a
  link by a path (`crate::x::f()`), `use super::x`, and a `use` inside a function or an inline
  `mod {}` give no edge, so the step does not see such a cycle (limitation
  `l-cycles-use-edges`, accepted; edges by paths need their own parsing of `crate::` and
  `super::` paths, a work after 1.2).
  A module that enters a cycle is a new line (a refusal), one that leaves it shortens the
  baseline (a refusal of a full run, as for any baseline step). The adapter refuses on: no
  document; a document that is not JSON, is empty (rustqual printed nothing) or text after the
  documents; a `member` that is not a string or a `report` that is not an object; a report
  without `coupling` or with `cycles` that is not an array of arrays of names (with `--config
  /dev/null` rustqual reads no `rustqual.toml`, so the refusal guards against an edit of the
  script and against a report without the coupling analysis, a broken `.rs` file: rustqual then
  says nothing about coupling and exits 0); the set of members that differs from the snapshot (a
  member missing, one outside the snapshot, a repeated one); and a stderr line that begins with
  `Warning:` once trimmed, as with `cargo-dupes`. `--config /dev/null` keeps a `rustqual.toml` of
  a directory above the tree from acting. The step needs `rustqual 1.8.3` (pin it with
  `step_<name>_version`; the script answers `--version`); the script is listed in `quality_files`
  by the owner, so an edit of it is a loosening knob.
  A fourth adapter, `find-dup-defs` (decision 82, work `w-gate-dup-defs`), judges near copies:
  it reads the output of `find-dup-defs --only rs --json --error-thickness <N> <directories>`
  and the stderr of the step, takes the members of the clusters of severity ERROR, and a line
  is `<kind>|<member name>|<file>` (a second member of one kind and name in a file is `|#2`, a
  third `|#3`) with the description `<cluster name>: also in <the other files>`. The name of a
  member is read from the tree, from the definition line `file:line` (the tool gives none, and
  the name of a cluster of the passes cross-name and type-3 is made of the names of its
  members): a cluster that gains or loses a member leaves the keys of the others as they were,
  a renamed member is a new line of its file, and a line that holds no definition refuses the
  step. The threshold and the directories
  stand in the command of the step in `dacc.toml`, a lever of the project: editing the command
  is the loosening `extra step `a` command changed`, and the baseline file grows only with
  `Dacc-Loosen`. The exit code 1 of the tool (an ERROR is in the output) is a report for this
  adapter alone (so setting this adapter on a step that had none is the loosening `extra step
  `a` adapter set (find-dup-defs: …)`); any other non-zero code refuses the step, and the other
  adapters read every
  non-zero code as before. The adapter refuses on output that is not one JSON document, a
  missing `groups` or `summary.total`, a total that is not the number of groups or is 0, an
  unknown severity, a member without `file` or `line`, a member whose definition line gives no
  name, and any line of stderr. The tool does not
  say that it could not parse a file, a directory that does not exist among others gives
  nothing, and it skips a directory named `build`, `dist`, `target` or `node_modules` (a whole
  component of a path) without a word: none of the three is judged (limitation
  `l-dup-defs-blind`, accepted; the build steps catch a syntax error only, a file in such a
  directory compiles). The step needs `find-dup-defs 0.19.7` (pin it with `step_<name>_version`).
  A changed adapter is the loosening above; the key entered on a step is free.

- Copies of working code are gone (work `w-gate-dupes`, decision D-010); the CLI answers are the
  same byte for byte, and the public API only grows: `dacc_scan::Kind` (the kind of a
  dependency: `Normal`, `Build`, `Dev`; `name`, `from_name`; `dacc-cli` read it from a copy of its
  own), `dacc_rules::is_package_name`, `dacc_journal::{ENTRY_PREFIX, entry_number}` (the
  position `journal.toml#N` of an event and its number) and `dacc_journal::time::civil_from_days`
  (a date from the days since 1970-01-01). `dacc-cli` now names `dacc-core` among its own
  dependencies (it was already in the graph through `dacc-journal`), for the calendar of
  `dacc_core::date`.

- Lints of the portfolio standard: the workspace carries `[workspace.lints.clippy]` and
  `clippy.toml`, the real `#[allow(` attributes are `#[expect(…, reason = …)]`, and the places that
  were over the thresholds at the introduction carry root `#![expect(…)]` attributes with
  the reason `LINT-DEBT: <N> places on <date>`. Lints with no places at the introduction are
  `forbid`. Allows that stay, each with a `reason`: the inner `#![allow(dead_code, …)]` of the
  shared test modules (a module that several test binaries include is used in part by each, so
  `expect` would be unfulfilled in some), the `#[allow(…)]` in the exported macros
  `declare_channels!` and `declare_taxonomy!` (the caller names the values, so an `expect`
  could be unfulfilled in a foreign crate), and the module-wide allow in
  `dacc-rules/tests/support/fixture.rs`. A new loosening knob guards the attributes: in a
  project whose parent commit already sets clippy lints in a manifest outside the registry
  directory (a `[workspace.lints.clippy]` or `[lints.clippy]` table, or the same keys as
  `clippy.<lint> = …`, `clippy = { … }`, `lints.clippy.<lint> = …`), a commit that grows the number
  of lines with `LINT-DEBT`, or of root `#![expect(`, `#![allow(` and `#![cfg_attr(` lines in
  `*.rs` outside the registry directory (counted by `git grep -c`), needs a `Dacc-Loosen` trailer
  (`lint debt grew (N → M)`, `root lint attributes grew (N → M)`); a decrease is free.
  `dacc-derive` and `dacc-rules-macro` are brought to the same standard, with no change of
  behavior.

- The tests step of the gate can run on a test machine of the clone (decision 85): the local
  git settings `dacc.testHost`, `dacc.testDir` and `dacc.testEnv` name an ssh destination, a
  directory on it and an optional environment file; the keys are read at the root of the clone, there is no
  environment variable, and `dacc.toml` is not involved. A gate over an export (the pre-commit
  hook, `work land`) copies the checked tree with `rsync`, and one ssh session under a lock of
  the machine directory compares the versions of `rustc`, `cargo` and `cargo-nextest` and the
  listing of the tree with the local ones, then runs `cargo nextest run` with the same arguments
  and a cleared environment; the verdict and the names of failed tests are those of a local run.
  Other versions or another tree refuse the gate; an unreachable machine, a failed copy, a lost
  connection or a busy lock print a line and the tests run here. Without `dacc.testHost` the gate
  is the same as in 1.1. The machine directory is per local build directory (`<dir>/gate/<name>-<hash>`) and can be deleted at any time. The system libraries of the machine are not compared.

- `cargo dacc commit` and `cargo dacc work done` wait for the journal lock before the commit
  lock (from 1.2.0), as the commands that write an event always did: the regeneration of a
  long `regen_command` no longer picks up the event of a parallel `work drop`, `work new` and
  the like into a foreign commit. The wait is `DACC_JOURNAL_LOCK_WAIT` seconds (by default
  that of the commit); the refusal is `lock-not-acquired`. A journal write whose commit was
  refused no longer rolls back an event that is already in HEAD or a file that changed after
  the write; it prints `journal rollback skipped: <why>`.

- The gate gives `CARGO_TERM_COLOR=never` to all its steps (the cargo steps, the attacks, the
  project command `gate_command`, the extra steps of a project and the test step on the test machine, where it is set after the
  environment file of the machine). With `CARGO_TERM_COLOR=always` in the environment of the
  user the attacks step refused an unchanged tree with `attacks log is inconsistent`: the
  `Doc-tests` header of its log came with ANSI escape sequences. The variable is older than
  `[term] color` of the cargo configuration, so the color set there is off in the gate steps
  too; the step logs in `target/gate-tree` are plain text now. The cargo runs the tool starts
  around the gate (`cargo test` of `work land --red-before`, `cargo deny` of `push-check`, the
  external gate of the hook) get it as well (work `w-gate-color`).

- The refusal `git-add-failed` of `cargo dacc work done` names the cause. The command builds the tree
  of the future commit in a temporary index and gave the stderr of git to `/dev/null`, so a path
  that does not exist (a cut path of a copied command) ended with `git add failed on the listed
  paths` and no cause, though the hint says that git names it above. The refusal now prints
  `cause:` and the lines of git (`fatal: pathspec '<path>' did not match any files`) before the
  verdict line, as `cargo dacc commit` does; with `--format json` the lines go to stderr and the
  `dacc-error` of stdout is the same; the temporary index is still removed on every outcome
  (work `w-git-add-cause`).

- The pre-commit hook of a tree with a tool of its own (a `tools/` manifest) prints the whole
  verdict of the external gate. It lost the parts of the line: `attacks N`,
  `tests: profile fast, skipped tests S, binaries B`, `not run: …`, `extra p of t` and the
  form of the records and journal-only tiers, so it printed `GATE OK (16 of 16)` where
  the direct gate prints `GATE OK (16 of 16; attacks 20; tests: profile fast, …)`. The hook
  now reads the JSON verdict back into the verdict of the gate and prints its text: there is
  one source of the line. The JSON gains `extra_passed` and `extra_total`, only when the
  project has extra steps (work `w-hook-verdict-tests`).

- `cargo dacc commit` of the content of a work (not the journal, not the work records, not a
  review record under `<doc>/review/`) prints a line before `next:` when a review snapshot of that
  work (`refs/dacc/reviewed/<w-slug>`) hangs and the message carries `Dacc-Work: <w-slug>`. If the
  tree of the commit is the tree of the snapshot (with the same forgiveness as the binding of a
  review: the review records, the journal, derived files, a raised `doctest_floor`, the upgrade
  notes), the line is a `note:`: the review must name this commit, because the snapshot hangs
  outside the history. If the trees differ, the line is a `warning:`: a review of the snapshot will
  not land (`review-not-durable`), the review must name a commit of the history, this one or a later
  content commit, and a new snapshot only helps to read it. The commit always goes through, the exit
  code and the verdict are the same; there is no key, and the line is not in the JSON outcome. A
  snapshot of another work and `work next` are silent (work `w-inflight-content-guard`).

- The exception of the external-names guard (decision 81) frees identifiers, not files (work
  `w-names-identifier-exception`): a file named by `doc/names-boundary.txt` was not judged at all; now
  a name in it is free only if it stands whole inside an occurrence of an identifier of the listed
  paths (the file name without its extension, with a `-` or a `_`, in the kebab and the snake form;
  the occurrence is not glued to a letter, a digit, a `-` or a `_`), in the step of the gate and in
  `push-check` alike. A listed file with a name anywhere else is refused. The verdict cache of
  `push-check` keys a listed file by the set of identifiers of its own commit.

- `cargo dacc digest` reads a cargo JSON line with text after the value. The log of a nextest step
  is one file for stdout and stderr, and nextest writes the forwarded line of cargo and its
  newline in two writes; the stderr of cargo (`error`) can land between them, and the line became
  `{…}error`, which the reader refused: the message was lost, a linker error without a span lost
  its section `errors without a span` and the tail of the log. A value with a `reason` is the
  cargo message now and the text after it is judged as a line of its own (a tail that starts a
  cargo line is read as one). A refused cargo JSON line names its class: `cut inside a value`,
  `not valid JSON` or `nested deeper than 1024 levels`, no longer always the depth. A piece of
  stderr before the `{` still loses the message: limitation `l-digest-stderr-before-brace`,
  accepted (work `w-digest-torn-line`).

- The loosening knobs introduced in 1.2.0 (lint debt and root lint attributes, quality-rules
  files and lint tables, extra steps of the gate, `tests_floor`, `harness_false_targets`,
  `commit_test_profile`) do not judge, after the fact, a commit whose tree pins `dacc-work`
  below 1.2.0: that commit was made before the knobs existed. This holds for the range checks
  only: `msg-check --range`, `push-check` and the recheck of the journal in the gate. A fresh
  landing (`work land`, `work done`) and the commit being created are new decisions of the tool
  and judge these knobs always, whatever the lock pins. The knobs of 1.0 and 1.1 judge every
  commit as before (work `w-loosening-knob-since`).

### Upgrade notes

Generated by `cargo dacc upgrade 1.1.0 1.2.0` from the `upgrade!` registry:

<!-- dacc:upgrade-notes 1.2.0 -->
- `from 1.2.0 dacc keeps a usage journal of its own builds and can sweep the
  build directories by it: the gate steps that build with --message-format=json
  (clippy, tests, doc, msrv-check, journal-check) and `cargo dacc run` append
  the hashes cargo names in its JSON (compiler-artifact, fresh ones too, and
  build-script-executed) to `<build directory>/dacc-sweep/used.tsv`, always,
  whatever the key says. The new optional dacc.toml key sweep_keep_days =
  "<days>" (a whole number of days, at least 1) turns the sweep on: at the end
  of `cargo dacc gate` (any tier, any verdict) and of `cargo dacc run`, at most
  once an hour per directory, the entries of each profile (.fingerprint, deps,
  build, examples of the form <name>-<16 hex>) whose hash was not used within
  the window are removed; an entry goes only when neither the journal nor the
  file times name a use within the window (the newest file time inside the entry
  counts, so a unit rebuilt by cargo by hand, an IDE or the `cargo dacc` alias
  stays whatever the journal says); the hashes of binaries and examples are
  taken from the hard-linked neighbour in deps/ or examples/ or from the
  .fingerprint of the package and target; incremental/<crate>-<13 base36> goes
  by the newest time inside. A profile whose cargo lock (.cargo-lock,
  .cargo-build-lock, .cargo-artifact-lock) is held is skipped and named, and so
  is a whole directory in which another dacc run is building now
  (`dacc-sweep/use.lock`, the reason is dacc build in progress; a build that
  meets a sweep in that directory says so on stderr and waits for it); a link is
  never removed or followed; a directory that is the filesystem root, the home
  directory, the repository root or holds no profile is refused. The new command
  `cargo dacc sweep [--dry-run] [--format json]` sweeps the build directories of
  the project that have a journal now (`--dry-run` only lists; without the key
  it is refused with `sweep-off`). A failure of the sweep prints one line on
  stderr and changes neither the verdict nor the exit code. Not swept: the
  directories whose builds dacc does not see in JSON (attacks, probe,
  msrv-attacks, msrv-probe, coverage, mutants, tool, tmp) and the directories of
  the test machine (limitation l-build-dir-sweep-scope). The key is not a
  loosening knob: it does not touch a verdict (work w-build-dir-sweep)`: nothing
  to change: without sweep_keep_days nothing is removed, as in 1.1; the only
  visible change is the directory dacc-sweep/ in each build directory the gate
  or the runner built in. To sweep, set sweep_keep_days = "3" (or another number
  of days) in dacc.toml and look first at `cargo dacc sweep --dry-run`; a
  dacc.toml with the key is not read by a tool older than 1.2.0 (unknown key):
  upgrade first. A sweep removes only what dacc's own builds did not use for the
  window, so a build that follows it starts from what the last builds named and
  from what has been rebuilt within the window, not from scratch (what the sweep
  does not see is named in the limitation: dylib and cdylib of path packages,
  doc entries, the builds of the `cargo dacc` alias in the DACC tree itself)
- `from 1.2.0 digest reads a cargo JSON line that has text after the value (the
  stderr of cargo between the line and its newline in the log of a nextest step)
  as the cargo message plus a line of text, and a refused cargo JSON line names
  why: cut inside a value, not valid JSON, or nested deeper than 1024 levels; in
  1.1.0 such a line was refused with `unreadable cargo JSON line (deeper than
  1024 levels, cut or not JSON)` whatever the cause, and its message was lost,
  among them the cause of a linker error without a span (work
  w-digest-torn-line)`: nothing to change: the digest of a log with such a line
  now names the error itself (and for a linker error the section errors without
  a span) instead of the unreadable line. A script that matched the whole text
  `deeper than 1024 levels, cut or not JSON` matches the start `unreadable cargo
  JSON line` now, and the reason follows in the brackets: `cut inside a value`,
  `not valid JSON` or `nested deeper than 1024 levels`
- `from 1.2.0 a Divergence work lands in the commit where its limitation is
  Resolved: work done and work land judge the full gate on the journal as it
  will be after the landing, so the ratchet of limitation states sees the work
  as landed; before, such a landing was refused`: nothing to do. To lift a
  limitation, write status: LimitationStatus::Resolved(crate::work::<w>) in its
  record and land the Divergence work with it: cargo dacc work done <w> -- <the
  record file>; this is the only path, since a commit with Resolved before the
  landing is refused and work land cannot lift it. Content that regen_command
  generates from (upgrade records, decisions) is committed first with the
  limitation Live. The review of the work names the content commit; for the one
  record its origin names, the change of status at the landing does not make it
  stale if the macro fields other than status are equal (comments and elements
  outside the fields are not compared); anything else does. A Defect work lands
  without resolving (Live after its landing is consistent) and gets nothing
  forgiven: its Resolved goes in a separate commit after the landing
- `from 1.2.0 the gate gives CARGO_TERM_COLOR=never to every process of its
  steps: the cargo steps, the attacks, the project command (gate_command), the
  extra steps of a project (step_<name>_command) and the test step on the test
  machine (set there after the environment file of the machine, so the file does
  not override it); in 1.1.0 the gate passed the color of the user environment
  on, and with CARGO_TERM_COLOR=always the attacks step refused an unchanged
  tree with `attacks log is inconsistent` (the Doc-tests header of the log came
  with ANSI escape sequences). The variable of the environment is older than
  `[term] color` of the cargo configuration, so the color set there is off in
  the gate steps as well (work w-gate-color)`: nothing to change in a project
  that only reads the gate's verdict: the verdict and the digest of a failed
  step are the same with or without color in the environment. The step logs in
  target/gate-tree (and the output of a step on the screen) are plain text now;
  a script of the project that read ANSI colors from them, or an extra step that
  wanted the color of the user environment, sets its own: pass --color always to
  the cargo command inside the step script. The cargo runs that the tool starts
  around the gate get never as well: cargo test of work land --red-before, cargo
  deny of cargo dacc push-check and the cargo run of an external gate that the
  hook starts. The color of the cargo that you run yourself (cargo build, cargo
  dacc run) is not touched
- `from 1.2.0 the refusal `git-add-failed` of `cargo dacc work done` prints
  `cause:` and the lines that git wrote to stderr (for a path that does not
  exist: `fatal: pathspec '<path>' did not match any files`), at most ten lines
  before the verdict line, as `cargo dacc commit` does; with `--format json` the
  lines go to stderr and the `dacc-error` of stdout is the same; in 1.1.0 `work
  done` gave the stderr of git to /dev/null, and the refusal said only that the
  tree of the future commit is not built, while its hint promised the cause in
  the output above (work w-git-add-cause)`: nothing to change: the code
  `git-add-failed`, the exit code 1 and the last line of the verdict are the
  same. A script that matched the whole output of the refusal gets extra lines
  (`cause:` and the lines of git) before the verdict line; read the code and the
  last line instead. With `--format json` stdout is the same and the lines of
  git are on stderr. The temporary index of the command is removed on every
  outcome, as before
- `from 1.2.0 the test step of the gate refuses, naming the target, when the
  manifest of a workspace member declares harness = false ([lib], [[bin]],
  [[test]], [[bench]] or [[example]]) for a target that the new optional
  dacc.toml key harness_false_targets does not name: nextest reads a target with
  a main of its own that answers nothing to --list as a binary without tests and
  does not run it, so such a target gave a green step with 0 tests. The key is a
  list of names separated by spaces, each target, member/target or
  member/kind/target (kind is lib, bin, test, bench or example), and every name
  must match exactly one target with harness = false in the workspace, in any
  form (a name of two or more targets refuses, naming them: write the narrowest
  form that tells them apart, member/target, or member/kind/target for targets
  of different kinds that share a name in one member (a `[[test]]` and a
  `[[bench]]`, `[lib]` and a `[[bin]]`)); a name with no such target refuses
  too, and so does a manifest that writes harness = false outside a target table
  (a dotted key, an inline table). The check is the same on the test machine; a
  project with gate_command does not run it. Adding a name to the key is a
  loosening (Dacc-Loosen), removing one is not. A named target that stays silent
  on --list is not run: only tests_floor catches it (limitation
  l-harness-named-silent; work w-nextest-harness-silent); The range checks
  (msg-check --range, push-check, the recheck of the journal in the gate) judge
  this knob only for a commit whose Cargo.lock pins dacc-work 1.2.0 or higher; a
  fresh landing (work land, work done) and the commit being created judge it
  always (work w-loosening-knob-since)`: a tree with a target harness = false
  does this before its first gate run on 1.2.0: teach the target to answer
  --list --format terse (libtest-mimic and criterion do; a bare main does not)
  and name it in harness_false_targets in dacc.toml (target, member/target or
  member/kind/target, so that the name matches exactly one target with harness =
  false in the workspace; for [lib] the package name), or set gate_command.
  Until then the test step refuses with the target named; a tree without such a
  target changes nothing. A dacc.toml with the key is not read by a tool older
  than 1.2.0 (unknown key): upgrade first
- `from 1.2.0 the pre-commit hook of a tree with a tool of its own (a tools/
  manifest) prints the whole verdict of the external gate, as a direct `cargo
  dacc gate` does: `GATE OK (16 of 16; extra 1 of 1; attacks 20; tests: profile
  fast, skipped tests 3, binaries 20)` with the attacks, the extra steps, the
  test profile, the steps not run and the form of the records and journal-only
  tiers; in 1.1.0 the hook read only the counts and the records tier from the
  JSON of the gate and printed `GATE OK (16 of 16)`. The JSON verdict of the
  gate gains `extra_passed` and `extra_total`, present only when the project has
  extra steps (work w-hook-verdict-tests)`: nothing to change in a project: the
  line is longer and the exit code of the hook is the same. A script that
  matched the line of the hook as exactly `GATE OK (<n> of <m>)` or `GATE OK
  (records tier: <n> of <m>)` matches its start instead (the records tier now
  ends with `; checked: <packages>`, as in the direct gate). A reader of the
  JSON verdict that refuses unknown fields reads `extra_passed` and
  `extra_total` too: the two fields appear only in the verdict of a project with
  extra steps, and they are the only change of the JSON that this work makes
- `from 1.2.0 `cargo dacc commit` of the content of a work (not the journal, not
  the work records, not a review record under <doc>/review/) prints a line
  before `next:` when a review snapshot of that work
  (refs/dacc/reviewed/<w-slug>) hangs and the commit carries the trailer
  `Dacc-Work: <w-slug>`: `warning: review snapshot of <w-slug> hangs and its
  tree differs from this commit <sha>: a review of the snapshot will not land
  (review-not-durable); …` when the tree of the commit differs from the tree of
  the snapshot (the review records, the journal, derived files, a raised
  doctest_floor and upgrade notes are not counted), `note: review snapshot of
  <w-slug> holds the tree of this commit: the review must name <sha>, …` when it
  is the same; in 1.1.0 the commit was silent, the review of the snapshot was
  left to a later `review-not-durable` of the landing (work
  w-inflight-content-guard)`: nothing to change in a project: the commit still
  goes through, the exit code and the verdict (`COMMIT OK <sha>`) are the same,
  and the line is absent without a snapshot of the work and from the JSON
  outcome. A script that reads the output of `cargo dacc commit` line by line
  sees one more line before `next:` and the verdict; the way out the line names
  is a review that names a commit of the history, this one or a later content
  commit (a new snapshot only helps to read it)
- `from 1.2.0 the scan generates, for each limitation record whose status it
  reads from the text (Live, Accepted or Resolved, or no status section), a
  constant assertion that the status class read from the text equals the class
  of the value the compiler sees (dacc_work::limitation_status_class): a type
  shadowing LimitationStatus in the record file, or any other divergence, is a
  build error naming the limitation slug (work w-limitation-status-agreement)`:
  nothing to do for a registry whose status text and value agree: it builds as
  before. A record whose status is not one of the three literal forms is not
  asserted. The text reader now knows raw strings and char literals: ls, show
  and status read such a record by its real status, not as it was misread
  before. If the build names a limitation, write its status in one of the three
  literal forms and remove the type or constant that shadows it
- `from 1.2.0 a commit that grows the number of lines with the lint-debt label,
  or of root #![expect(, #![allow( and #![cfg_attr( lines in *.rs outside the
  registry directory, is a loosening of the ratchet when the parent commit
  already sets clippy lints in a manifest outside the registry directory (a
  `[workspace.lints.clippy]` or `[lints.clippy]` table, or the same keys written
  as `clippy.<lint> = …`, `clippy = { … }` or `lints.clippy.<lint> = …`):
  without a Dacc-Loosen trailer the hook and the gate refuse it as
  loosening-unstated and name the knob (lint debt grew, root lint attributes
  grew). Counted by git grep -c, a decrease is free (work w-lints-standard). The
  range checks (msg-check --range, push-check, the recheck of the journal in the
  gate) judge this knob only for a commit whose Cargo.lock pins dacc-work 1.2.0
  or higher; a fresh landing (work land, work done) and the commit being created
  judge it always (work w-loosening-knob-since)`: existing root attributes do
  not matter: only a growth of the count against the parent is a knob, an equal
  or smaller count is free. Pay the debt down instead of growing it: fix the
  place and remove its root attribute. A deliberate growth carries a
  Dacc-Loosen: <reason> trailer from a profile that holds the loosen right. Lint
  debt growth is judged like the files of u-1-2-0-quality-files: by every commit
  of the work at landing, by unpushed commits at push-check
- `from 1.2.0 the boundary list doc/names-boundary.txt no longer frees a listed
  file as a whole: the external-names step of the gate and push-check free only
  the identifiers of the listed paths. An identifier is the file name of a
  listed path without its extension, if it holds a `-` or a `_`, in the kebab
  and the snake form (a directory is not one; a name without a separator, as
  `journal`, is not one). A name in a listed file is free only if it stands
  whole inside an occurrence of an identifier that is not glued to a letter, a
  digit, a `-` or a `_`; every other occurrence of a name, one that crosses the
  edge of an identifier or stands in a longer slug included, is refused like in
  any other file (`external name in file: <path>`; push-check names the file and
  the commit). The list itself is judged as before: its comments and directives,
  not its path lines. The verdict cache of push-check keys a listed file by the
  set of identifiers of the list of its own commit`: nothing to change if every
  listed file holds a name only inside identifiers of the listed paths.
  Otherwise the gate refuses the file: rewrite the text so that the name stands
  only in such an identifier, as the registry of a listed work cites its slug,
  or take the file off the list; the list is a protected file (quality_files),
  so an edit of it takes a Dacc-Loosen trailer, and its header may still say
  that its files are not judged: update it there. A project without
  doc/names-boundary.txt or without the list of external names is not affected.
  Pushed history needs no rewriting: push-check judges commits after the history
  boundary only, and a verdict of an earlier tool version is not counted by
  1.2.0. An unpushed commit made before the upgrade is judged by the new rule; a
  leak in it is fixed only by rewriting the unpushed commits (as in
  u-1-2-0-quality-files)
- `cargo dacc hook pre-push no longer judges the pushed commits itself: in 1.1.0
  it checked the landings in the journal, the external names and the dependency
  policy (cargo deny), and from 1.2.0 it only refuses archive branches, a push
  to an address that is not a configured remote (by name, url or pushurl), a
  pushed commit without a verdict of the current tool version, and a pushed tip
  without a tip verdict. The checks moved to the new command cargo dacc
  push-check [<remote>] [--tip <rev>] (decision 83, work w-push-check), which
  judges the commits not yet on the remote (messages, journal landings, external
  names, cargo deny on the tip against a fresh advisory database) and records a
  verdict per commit in .git/dacc-push-verdicts; a verdict holds for the tool
  version that wrote it and for the current list of external names. A project
  whose own hook calls cargo dacc hook pre-push gets refusals on every push
  until push-check has run`: run cargo dacc push-check [<remote>] before every
  push; for a tag or a branch that is not HEAD name the tip: cargo dacc
  push-check <remote> --tip <ref>. A repeated run checks only the commits
  without a verdict of the current tool version, and a new tool version asks for
  the verdicts again. After the push the range from the remote branch to the tip
  is empty, so push-check is a command for before the push, not for a runner on
  a server; a server check calls cargo dacc gate --full, cargo dacc msg-check
  --range <before>..<after> and cargo dacc gate --journal-only --base <before>
  --at <after>
- `from 1.2.0 any edit of a quality-rules file is a loosening of the ratchet:
  without a Dacc-Loosen trailer the commit-msg hook and the gate refuse it as
  loosening-unstated and name the knob, and a work that lands it needs a profile
  with the loosen right (loosen-denied otherwise). Tightening cannot be told
  from loosening by text, so every edit counts. Protected files: clippy.toml,
  .clippy.toml, deny.toml, rustqual.toml, dupes.toml and .dupes-ignore.toml (the
  settings files of cargo-dupes: they switch its check off) in any directory,
  .cargo/config.toml and the old name .cargo/config under any directory, every
  file named by the new dacc.toml key quality_files (it adds to that list; an
  element without a `/` is a file name in any directory, an element with a `/`
  is a path from the root: the path itself and everything under it, so a
  directory protects its files; an element with a trailing `/` is a directory
  from the root and protects only what is under it, so `ci/` and `ci` are
  different elements; an absolute element, one with a `.` or `..` component and
  an empty one are refused as a settings error), and the lint tables of every
  Cargo.toml ([lints], [lints.*], [workspace.lints], [workspace.lints.*] and
  dotted keys lints.* or workspace.lints.*), compared by their code lines. A
  file listed in the new key quality_baselines may only shrink. Knobs: `quality
  file changed: <path>`, `lints table changed: <path>`, `lints table missing:
  <path>` (a new package manifest, absent in the parent and with a [package]
  table in its code, that has no lint table; a renamed manifest counts by the
  new path), `quality baseline grew: <path>`, `quality_files narrowed:
  <element>` and `quality_baselines narrowed: <element>`. Free: an edit that
  touches only comments or blank lines of a Cargo.toml, [workspace.dependencies]
  and every other part of a manifest, a baseline edit that only deletes or
  reorders lines, adding an element to or introducing either key. A merge that
  edits a protected file when it resolves a conflict is judged like any commit
  (work w-rules-protection). The range checks (msg-check --range, push-check,
  the recheck of the journal in the gate) judge this knob only for a commit
  whose Cargo.lock pins dacc-work 1.2.0 or higher; a fresh landing (work land,
  work done) and the commit being created judge it always (work
  w-loosening-knob-since)`: nothing to change if the tree edits none of these
  files. A commit that edits one carries a Dacc-Loosen: <reason> trailer, and
  the work lands from a profile with the loosen right. To protect more files set
  quality_files in dacc.toml; for a shrink-only file of accepted violations set
  quality_baselines = "<path>". A dacc.toml with these keys is not read by a
  tool older than 1.2.0 (unknown key): upgrade first. A landing judges every
  commit with its Dacc-Work trailer, planning ones too (git log --grep
  "Dacc-Work: <w-slug>"), even one made before 1.2.0: a work with a commit that
  turns a knob listed above lands only from a profile with the loosen right.
  Pushed history needs no rewriting unless loosen_requires_signature is set:
  then every commit of the work that turns a knob, an early one too, must be
  signed. An unpushed commit that turns a knob takes a Dacc-Loosen trailer
  before push-check
- `from 1.2.0 the gate names the number of passed tests in the verdict of a full
  run (`tests passed N` in the line, `tests_passed` in JSON) and the new
  optional dacc.toml key tests_floor is a lower bound on it: below the floor the
  test step refuses and names the number and the floor, so a runner or an alias
  in .cargo/config.toml of the tree that runs no test no longer gives a green
  step. Without the key nothing is checked, as in 1.1. The floor is compared on
  a landing, `gate --full` and a tree without commit_test_profile (on the test
  machine too); the commit tier with a profile, the records tier and a project
  with gate_command (the project command replaces the test step, so there is no
  number) do not compare it, and the verdict says `tests floor F not checked
  (commit test profile, records tier or gate_command)`. The test step also pins
  the nextest flag --success-output=never (the output of a passing test stays
  out of the log, so a line it prints cannot pass for a Summary); a nextest
  older than the pinned tool that does not know the flag refuses loudly.
  Lowering or removing the key is a loosening (Dacc-Loosen); entering and
  raising it are not (work w-gate-tests-floor). The range checks (msg-check
  --range, push-check, the recheck of the journal in the gate) judge this knob
  only for a commit whose Cargo.lock pins dacc-work 1.2.0 or higher; a fresh
  landing (work land, work done) and the commit being created judge it always
  (work w-loosening-knob-since)`: nothing to change: without tests_floor the
  behaviour is that of 1.1, and the verdict line only gains `; tests passed N`
  after the attacks (a script that matches the whole line, not a part of it,
  needs the new part). To close the gap, set tests_floor = "<number>" in
  dacc.toml to the number of passed tests of a full run (`cargo dacc gate
  --full`, the line `tests passed N`); a dacc.toml with the key is not read by a
  tool older than 1.2.0 (unknown key): upgrade first
- `from 1.2.0 a project can require a record for every direct third-party
  dependency of its workspace members: doc/workspace.tsv has two new fields, the
  seventh ext= with the direct dependencies of the member that are not members,
  as <name>:<kind>:<source> (kind normal, build or dev, source registry, git or
  path; for example ext=chrono:normal:registry,syn:build:registry), ordered by
  name and then normal, build, dev, and the eighth publish=yes|no, taken from
  the publish key of cargo metadata (an empty list is no), and the registry has
  a new record kind third_party in doc/third_party/ (slug tp-<package>), read by
  ls, show, find, refs and where. Its required fields are title, package,
  rationale (text) and in_product, attack_surface, security_function (the one
  enum Rating: Yes, Indirect, No), then an empty optional section after the
  semicolon. The scan computes in_product from the snapshot: Yes when a
  published member has the package as a normal dependency, Indirect when only as
  a build one, No otherwise (only dev, or only unpublished members). The check
  is on only when the registry has at least one third_party! record and the
  project keeps doc/workspace.tsv (without the snapshot there is nothing to
  compare with, and the build passes): then the build of the registry crate
  refuses a dependency without a record, a record of a package that no member
  depends on directly, two records of one package and an in_product that differs
  from the computed one (ScanError::ThirdParty), and a snapshot without ext= and
  publish= (ScanError::StaleSnapshot). A registry without records builds as
  before, and a snapshot of 1.1.0 with six fields is read`: only a project that
  keeps doc/workspace.tsv does this: run cargo dacc emit workspace and commit
  the snapshot (cargo dacc commit regenerates it itself). Until then the gate
  step workspace, cargo dacc rules and cargo dacc status report it stale; the
  registry build is not refused, a snapshot of six fields is read. A project
  that wants the check adds doc/third_party/tp-<package>.rs per direct
  third-party dependency of any member and kind:
  dacc::third_party!("tp-<package>", title: NonEmptyStr::new("what it is for"),
  package: NonEmptyStr::new("<package>"), in_product: Rating::Yes,
  attack_surface: Rating::No, security_function: Rating::No, rationale:
  NonEmptyStr::new("why"),); (dacc_work::third_party! on the layer crates).
  in_product must equal the value the scan computes. A script reads ext= and
  publish= as the seventh and eighth tab-separated fields, absent in 1.1.0
<!-- /dacc:upgrade-notes -->

## 1.1.0 — 2026-12-14

A project that keeps its registry with DACC no longer edits its own files when
a release comes, starts in one command, and reads its upgrade from the tool.
What the release gives:

- Rule patterns (decision 70): alternatives `a | b`, string literals and a
  bounded gap `..N` in a pattern, and package-name patterns in `members`; a
  pattern of 1.0 means the same, and one rule replaces many scripts.
- `cargo dacc init` (decision 75): a registry crate on the facade `dacc` as a
  workspace member, `dacc.toml`, `AGENTS.md`, drafts of the first records, the
  profile of the owner and the command that lands the first work, in one
  command; a registry directory that is missing, `adr` apart, counts as empty,
  so no `.gitkeep` stubs.
- The form of the records is frozen (decision 76): within 1.x the required
  fields of a record macro do not grow, a new field arrives as an optional one
  in a section after `;`, and the sample `examples/frozen-registry`, built in
  every gate run, holds a record of every kind: a record in the 1.1 form builds
  on every 1.x release without edits.
- One `include!` and the facade (decision 76): a registry depends on `dacc` and
  `chrono` alone and includes everything the scan generates with one line, so a
  new generated file does not touch `lib.rs`; the old form with the layer
  crates builds as before.
- A tool newer than the tree (decision 76): the tool works with a tree that
  pins an older `dacc-work` of the same major, from 1.1, and leaves the
  generated files to the pinned version, so a release forces no commit on a
  project; raise the pin when the project wants the release.
- An action in the `upgrade!` records (decision 76): `Required` or `None`;
  `cargo dacc upgrade` shows the required steps first with their `how` and the
  others one line each, and the `how` of the records of DACC itself since 1.1
  is at most 900 bytes.
- The steps ship with the tool: the `upgrade!` records of DACC are built into
  the binary, so `cargo dacc upgrade` answers in any project without a
  `doc/upgrade/` of its own (`--registry` reads the project's own); the route
  from 0.6.0 is `doc/upgrade/GUIDE.md`, rehearsed twice on a clone of pilot B,
  before the limitation status of decision 78, which the rehearsals do
  not cover (the page says so).
- Answers within a ceiling (decision 73): the reading commands answer with at
  most 8 KB and name the cut, `cargo dacc run` runs cargo and answers with the
  digest of its log, and `cargo dacc digest` reads an existing log and folds the
  repeats.
- The test step of the gate runs `cargo nextest` (decision 74): install
  cargo-nextest before the first gate run, unless the project sets
  `gate_command`.
- A records tier of the gate (decision 77): a commit of registry records, the
  journal and generated files passes a shorter tier without the code probe and
  the attacks; landing and CI run the full tier as before, and the verdict
  names the tier.
- A limitation status (decisions 77 and 78): the optional `status` of a
  `limitation!` record is `Live` (the default), `Accepted(reason)`, which needs
  no Divergence work and holds no slice, or `Resolved(work)`, which names the
  work that removed the divergence; `cargo dacc status` counts the accepted
  ones and `cargo dacc ls limitation` shows the status. The build of the
  registry judges the status against the journal (the ratchet of the Fixed
  section below).
- `cargo dacc emit all` (decision 77) regenerates everything generated:
  `AGENTS.md`, the workspace snapshot, the rule projections, the upgrade-notes
  blocks of this file and then `regen_command`; `--check` judges them at once.
- The macro crate `dacc-rules-macro` (the `check_crate!()` of the facade) follows
  the rules crate: it takes the member name from `CARGO_PKG_NAME` and calls
  `check_member`, so a rule limited to `members` applies per crate (without the
  name such a rule is a compile error, never a silent pass), and it judges
  `benches/`, `examples/` and `build.rs` besides `src/` and `tests/`. The call
  `dacc::check_crate!();` is unchanged. `dacc-derive` is unchanged since 1.0.0.
  `cargo semver-checks` does not read proc-macro crates, so the release check
  looks at their diff since the tag of the last release.

### Upgrade notes

Generated by `cargo dacc upgrade 1.0.0 1.1.0` from the `upgrade!` registry. The
block below is written by `cargo dacc emit changelog`, `cargo dacc commit`
regenerates it, and the gate step `changelog` refuses a stale one; the prose
around the block is yours.

<!-- dacc:upgrade-notes 1.1.0 -->
- `the reading commands of the access layer answer within a ceiling of 8192
  bytes, and cargo dacc digest folds the repeats of one message (RFC-0004,
  decision 73, work w-access-budgets). First, the ceiling: show, refs, find,
  brief, where, digest and run answer with at most 8192 bytes, in text and in
  JSON (for digest and run the whole outcome and, in text, the log: line and the
  verdict), counted in bytes and not in characters (a Cyrillic letter is two
  bytes); map, ls and state keep their own ceilings. The result of a tool lives
  in the context of an agent for hundreds of turns and every turn pays for it
  again, so the ceiling matters, not the mean: before, cargo dacc find dacc
  answered with 104 KB, show of a review with up to 35 KB, and the digest of a
  log of pilot A with compile errors with up to 106 KB in text and 138 KB in
  JSON (10% of the 200 saved logs were over 51 KB). Second, the cut is explicit
  and structural: the JSON is always well-formed and carries the fields shown,
  total and truncated as ls does (the dacc-digest object gains exactly these
  three and no other field; the fields of its messages are the same; where
  --format xml gains <truncated shown="" total=""/> when it is cut), and in text
  the last line before the verdict (the last line of show, refs, find, brief and
  where, which have no verdict) is shown X of Y with the way to the rest; the
  unit of the cut is an item, never half a line or half of a multibyte
  character: show cuts a long record at a line and names the dropped lines (the
  whole record: cargo dacc show <id> --full), find asks for a narrower query and
  does not name --full, refs, brief and where name --full, digest and run name
  the log and cargo dacc digest <log> --full, and the line also gives the exact
  number of errors, failed tests and warnings of the whole log, which the cut
  never hides. Third, --full lifts the ceiling of show, refs, find, brief, where
  and digest (it is for an explicit request, not a habit); map, ls, state and
  the other commands of the access layer refuse it as an unknown argument (the
  gate keeps its own --full, a tier of the gate), and run refuses --full before
  the first -- with run-arg-refused (exit 2) and names cargo dacc digest <log>
  --full, because its log is kept whole (after -- the word still reaches the
  test binary). Fourth, the digest folds messages by code and text: the place is
  no longer part of the key, so one entry holds the count and the places, and a
  log of 583 errors with 79 distinct code and text pairs (11 codes) is 79
  entries and not 583; in text a folded message is one line that names the first
  three different places and the number of the others, error[E0425] … (×6, at
  a.rs:142:40, a.rs:143:40, a.rs:144:40, +3 more) (with two or three places all
  of them are named, a place repeated on two cargo targets is named once), and a
  single message keeps its line error[E0308] src/lib.rs:5 mismatched types; when
  an answer names fewer places than a message repeats, the line before the
  verdict says places: … every place: cargo dacc digest <log> --full (for run,
  the log of the run), also when nothing is cut; with --full the text names
  every place and the JSON gives one record per different place with the six
  fields of before and count equal to the repeats on that place (the form before
  the folding; the sum of the counts is the count of the message, repeats with
  no place make a record with an empty file), while without --full the JSON
  record is folded: count is the number of repeats and file, line and column are
  the first place and no field is added; this holds for the short format, the
  JSON of cargo and the text form alike, and for warnings. Fifth, when the
  answer is cut the order of what stays is errors, then failed tests, then
  warnings, and the warnings go first; within errors the earliest stay (the root
  cause comes first and the derivatives that Digest::settle appends go last);
  the lines suppressed and source: are always there (the invariant
  i-digest-source), and the text lists errors, then failed tests, then warnings
  (before: errors, warnings, failed tests). Sixth, the text of the digest calls
  the skipped tests of nextest skipped: passed 0, skipped 740; libtest keeps
  ignored, and a log with both prints both; a nextest log without skipped tests
  says skipped 0; the JSON fields passed, ignored (the skipped tests are in it)
  and the rest do not change. The invariant i-access-budget and its two tests
  (access-budget-enforced, digest-budget-enforced) hold the ceiling.`: nothing
  to change in a project that does not read these answers by program. A program
  that read the whole output of show, refs, find, brief or where now gets at
  most 8192 bytes (bytes, not characters; 12 of the 806 records of DACC's own
  registry are over, the reviews): the text ends with the line `shown X of Y`
  naming the way to the rest, the JSON gains truncated, shown and total, the
  exit code stays 0. Ask again with --full (show, refs, brief, where) or with a
  narrower query (find). map, ls and state keep their own ceilings and refuse
  --full as an unknown argument. cargo dacc emit all refreshes AGENTS.md; see
  adr-2026-073
- `cargo dacc ls, show, refs and find know the records intake!, component! and
  rule!: ls takes the kinds intake, component and rule, with the status of an
  intake equal to its outcome (Open, BecameWork, DecidedBy, Answered, Noted,
  Rejected), of a component equal to its rules entry (macro or exempt) and of a
  rule equal to clean or debt by its known debt, and with --status filtering
  them as it does for the other kinds; a component and a rule have no title, so
  ls and find print a summary of the fields instead (member, subsystem and
  owner; measure and parameters); show gives these three kinds a new JSON field
  "fields" (an object of the parsed fields of the record, null for a field the
  record lacks; the other kinds answer as before, without the field) and prints
  the fields before the source in text; refs links an intake with the works,
  decisions, specifications and invariants it names and with the works that name
  it, a component with its workspace member (kind member) and, when its rules
  entry is Macro, with every rule, and a rule with its origin decision and with
  the components under it, and a link that no record names itself carries "via":
  "rules-entry" in JSON and (via rules entry) in text; the kind values that
  find, where and survey print widen by intake, component and rule, drift counts
  anchors named by these records as referenced, and AGENTS.md gains a line
  naming ls, show, refs and find with the kinds of ls`: nothing to do: new kinds
  and keys only. ls takes the kinds intake, component and rule (the status is
  the outcome of an intake, the rules entry of a component, clean or debt of a
  rule) and --status filters them; show gives them a JSON field fields; refs
  links them. A script that matches on the kind of a record in dacc-ls,
  dacc-show, dacc-refs or dacc-find output adds intake, component and rule (a
  wildcard arm is enough) and ignores the optional key via in dacc-refs entries.
  Read these records with cargo dacc ls, show and refs, not with ripgrep over
  doc/intake, doc/component and doc/rule; cargo dacc emit all refreshes
  AGENTS.md
- `a rule! record can require that the dependency graph of the workspace members
  has no cycle: dacc_rules::Measure has a new variant Acyclic { kinds }, a graph
  measure (dacc_rules::MeasureOf::is_graph is true for it) judged by the scan of
  the registry from doc/workspace.tsv when the registry crate is compiled, not
  by check_crate!() and not by the gate step rules; kinds is a list of normal,
  build, dev: the edges of these kinds make the graph, and an empty list takes
  all three, so a cycle that only a dev-dependency closes is seen by the check
  over all kinds and is not seen by the check over normal and build; the scan
  generates one assertion per rule, const _: () =
  assert!(dacc_work::graph_is_acyclic(&r_<name>::RULE, &[<members>],
  &[("<from>", "<to>", dacc_work::DepKind::<Normal|Build|Dev>), ...]),
  "<message>"), and the compiler decides from the record which kinds count and
  whether the graph has a cycle, in any part of the graph and not only the part
  reachable from the first member, so a cycle breaks the build of the registry
  crate with error E0080 and a message that names the rule, the kinds and one
  cycle as a closed path (alpha -> gamma -> beta-two -> alpha), found by the
  scan as a hint for the reader; new public API: dacc_work::graph_is_acyclic (a
  const function over a rule record, the member names and the edges of the
  snapshot; an edge to a name that is not in the member list and a record of
  another measure are not acyclic, the judgement is closed) and the attacks of
  the module dacc_work::graph_attacks; the measure has no known debt: an acyclic
  rule with a known entry is refused when the record is scanned (break the
  cycle, or narrow the kinds); a dependency in the snapshot on a name that is
  not a member is refused when the registry is built, because the graph cannot
  be judged then, and so is a registry that has the rule and no
  doc/workspace.tsv or a snapshot with no members; the dacc.rules projection
  gains the measure acyclic with the single list parameter kinds (kinds= is
  empty for every kind, the kinds are separated by a semicolon); a projection
  without the new measure is read and written byte for byte as before and an
  older tool refuses a dacc.rules with it as an unknown measure; the ratchet
  gains the knob kinds narrowed for it, the same that BannedEdges has: some kind
  that was in the check is not in it now (an empty list is all three kinds, the
  order of the kinds is not a change), besides the existing dacc.rules rule
  removed; including a kind and adding the rule are free; check_crate skips the
  rule, so Verdict::scope_files has no entry for it and the gate step rules
  never reports rule-scope-empty for it`: to require an acyclic member graph
  create doc/rule/r-<name>.rs: dacc_work::rule!("r-members-acyclic", origin:
  crate::adr::adr_..., measure: dacc_rules::Measure::Acyclic { kinds:
  &["normal", "build"] }, known: &[]) and run cargo dacc emit rules; the rule
  needs doc/workspace.tsv (cargo dacc emit workspace first). kinds is written:
  &[] checks all three kinds, &["normal", "build"] leaves dev out (the usual
  choice); a kind other than normal, build or dev, or listed twice, is refused.
  A cycle breaks the build of the registry crate with E0080 naming the rule, the
  kinds and the cycle; fix it by removing a dependency from a manifest and
  regenerating the snapshot, or narrow the kinds (Dacc-Loosen trailer). The
  measure has no known debt; an older tool refuses a dacc.rules that has it; see
  adr-2026-068
- `three names of the public Rust API changed so that the clippy lints of the
  standard hold on it: the variant dacc_journal::Proof::MutationProof is now
  Proof::Mutation (the journal, the key mutation_proof, the flag
  --mutation-proof and the output of every command are unchanged, and journals
  written before the change are read as before), the variants of
  dacc_work::Discharge lose the prefix By (Discharge::ByObligation is
  Discharge::Obligation, Discharge::ByDecision(adr) is Discharge::Decision(adr),
  Discharge::BySpecification(rfc) is Discharge::Specification(rfc)), and
  dacc_scan::check_inline_links is generic over the hasher of the set:
  check_inline_links<S: BuildHasher>(text, file, anchors: &HashSet<&str, S>)`:
  (1) in obligation! records and in Rust code that builds or matches
  dacc_work::Discharge: ByObligation -> Obligation, ByDecision( -> Decision(,
  BySpecification( -> Specification( (a project that followed the 0.6.0 step
  naming the old spellings applies this after it). (2)
  dacc_journal::Proof::MutationProof -> Proof::Mutation in Rust code; the
  journal, the key mutation_proof and the flag --mutation-proof are unchanged.
  (3) dacc_scan::check_inline_links is generic over S: BuildHasher: a call with
  a std HashSet compiles as before, but a set built in the call
  (&v.iter().copied().collect()) now needs its type named (HashSet<&str>), else
  E0283; code that names the signature (fn pointer, wrapper) takes the same S
- `a rule! record can ban a dependency edge between two members of the workspace
  snapshot: dacc_rules::Measure has a new variant BannedEdges { from, to, kinds,
  reason }, a graph measure (dacc_rules::MeasureOf::is_graph is true for it, as
  for LintsInherited) judged by the scan of the registry from doc/workspace.tsv
  when the registry crate is compiled, not by check_crate!() and not by the gate
  step rules; from and to are package names of members, the edge is directed (a
  ban on the edge a -> b does not ban b -> a), kinds is a list of normal, build,
  dev, and an empty list bans the edge in every kind; the reason is required and
  not empty (a reason of blanks is refused); for every edge of the snapshot from
  the member from to the member to the scan generates const _: () =
  assert!(dacc_work::edge_not_banned(&r_<name>::RULE, "<from>", "<to>",
  dacc_work::DepKind::<Normal|Build|Dev>), "<message>"), and the compiler
  decides from the record whether the pair and the kind are banned, so a banned
  edge breaks the build of the registry crate with error E0080 and a message
  that names the rule, the kind, the edge from -> to, the reason and the
  manifest of the member from; an edge of the snapshot that the rule does not
  ban, and the opposite direction, build as before; new public API:
  dacc_work::DepKind, dacc_work::edge_not_banned (a const function over a rule
  record and the facts of one edge; a record of another measure bans nothing and
  allows nothing) and the attacks of the module dacc_work::graph_attacks; the
  measure has no known debt: a banned-edges rule with a known entry is refused
  when the record is scanned (remove the dependency, or narrow or remove the
  rule); a member name that is not in the snapshot (a typo, a renamed or removed
  member) is refused when the registry is built, because a ban on nothing bans
  nothing, and so is a registry that has the rule and no doc/workspace.tsv; the
  dacc.rules projection gains the measure banned-edges with the parameters from,
  to, kinds (kinds= is empty for every kind, the kinds are separated by a
  semicolon) and reason (commas and semicolons in it are escaped like in any
  text parameter); a projection without the new measure is read and written byte
  for byte as before and an older tool refuses a dacc.rules with it as an
  unknown measure; the ratchet gains two knobs named by the measure: edge
  changed (the pair from, to differs, the old edge is free now) and kinds
  narrowed (some kind that was banned is not banned now; an empty list is all
  three kinds, the order of the kinds is not a change), besides the existing
  dacc.rules rule removed; widening the kinds, rewording the reason and adding
  the rule are free; check_crate skips the rule, so Verdict::scope_files has no
  entry for it and the gate step rules never reports rule-scope-empty for it`:
  to ban an edge create doc/rule/r-<name>.rs:
  dacc_work::rule!("r-core-below-cli", origin: crate::adr::adr_..., measure:
  dacc_rules::Measure::BannedEdges { from: "dacc-core", to: "dacc-cli", kinds:
  &[], reason: "the core is the lowest layer" }, known: &[]) and run cargo dacc
  emit rules (cargo dacc emit workspace first: the rule needs doc/workspace.tsv
  and both members in it). All four parameters are written, kinds: &[] bans
  every kind, the edge is directed, one record per pair; a name that is not a
  package name, from equal to to, a bad kind or an empty reason is refused. A
  banned edge breaks the build of the registry crate with E0080; remove the
  dependency from the manifest of from and regenerate the snapshot, or narrow or
  remove the rule (Dacc-Loosen trailer). No known debt: remove an existing edge
  first. The registry crate needs dacc-work (dacc_work::edge_not_banned); see
  adr-2026-068
- `a rule! record can allow a build script only to named members of the
  workspace snapshot: dacc_rules::Measure has a new variant BuildScripts {
  allowed }, a graph measure (dacc_rules::MeasureOf::is_graph is true for it)
  judged by the scan of the registry from doc/workspace.tsv when the registry
  crate is compiled, not by check_crate!() and not by the gate step rules;
  allowed is a list of package names of members, an empty list is legal and
  means that nobody has a build script, the names are distinct and the order
  does not matter; a member of the snapshot with build=yes that is not named in
  allowed breaks the build of the registry crate with error E0080 and a message
  that names the rule, the member and its manifest; the scan generates for every
  member of the snapshot const _: () =
  assert!(dacc_work::build_script_allowed(&r_<name>::RULE, "<member>",
  <true|false>), "<message>"), where the fact is whether the snapshot gives the
  member a build script, and for every name in allowed also const _: () =
  assert!(dacc_work::build_allowance_needed(&r_<name>::RULE, "<member>",
  <true|false>), "<message>"), so a name in allowed whose member has no build
  script is a stale permission and breaks the build too (the ratchet is two-way
  as for the other measures: without it a build script would return to that
  member without a Dacc-Loosen); new public API: dacc_work::build_script_allowed
  and dacc_work::build_allowance_needed (const functions over a rule record and
  the facts of one member; the names are compared whole, and a record of another
  measure is judged by neither: the judgement is closed) and the attacks of the
  module dacc_work::graph_build_attacks; the list is the list of permissions, so
  the measure has no known debt: a build-scripts rule with a known entry is
  refused when the record is scanned; a name in allowed that is not a member of
  the snapshot (a typo, a renamed or removed member) is refused when the
  registry is built, and so is a registry that has the rule and no
  doc/workspace.tsv or a snapshot with no members; the dacc.rules projection
  gains the measure build-scripts with the single list parameter allowed (the
  names are separated by a semicolon); a projection without the new measure is
  read and written byte for byte as before and an older tool refuses a
  dacc.rules with it as an unknown measure; the ratchet gains the knob allowed
  widened for it: a name in allowed that the old rule did not have, one knob per
  added name, besides the existing dacc.rules rule removed; removing a name,
  reordering the names and adding the rule are free; check_crate skips the rule,
  so Verdict::scope_files has no entry for it and the gate step rules never
  reports rule-scope-empty for it`: to keep build scripts to a few members
  create doc/rule/r-<name>.rs: dacc_work::rule!("r-build-scripts", origin:
  crate::adr::adr_..., measure: dacc_rules::Measure::BuildScripts { allowed:
  &["dacc-doc", "demo-doc"] }, known: &[]) and run cargo dacc emit rules (cargo
  dacc emit workspace first: the rule reads build= of doc/workspace.tsv, not
  build.rs). allowed: &[] allows no build script; names are package names,
  distinct, in any order. A member with build=yes that is not named breaks the
  build of the registry crate with E0080; fix it by removing the build script or
  adding the member to allowed (Dacc-Loosen trailer). A name whose member has no
  build script breaks the build too: remove it in the same commit. No known
  debt; one record per project; see adr-2026-068
- `cargo dacc digest reads the two forms in which the main consumer project
  writes its logs, and cargo dacc run gets a verb for the second one (decisions
  71 and 73, work w-digest-nextest). First, the short message format: a log made
  with --message-format=short has one line per diagnostic, src/a.rs:10:5:
  error[E0425]: text, and the digest now names the code, file, line, column and
  text of every distinct error and warning of such a log (before, it named only
  error: could not compile); the line is a diagnostic only outside the output of
  a running test, as the heads of the ordinary form are, and only when it has
  the form file:line:column: with a path (a time stamp, words before the path or
  a quotation in the middle of a line are not one); error: could not compile
  stays a derivative that folds into the count while a root is named. Second,
  cargo nextest run: a failed test is named once, as binary test (nextest
  repeats it in the final summary and in every retry; the last attempt gives the
  panic place and message), an outcome with no panic — TIMEOUT, SIGKILL,
  SIGSEGV, SIGABRT, an exit code — is named by its cause instead of being lost,
  a failure that the Summary line counts and the log does not name stays as (not
  named in the log), the passed and the skipped tests come from the Summary line
  (so the quiet profile without PASS lines reads as the default one; skipped
  fills ignored, because nextest does not tell ignored from filtered out, and is
  not a test that ran), everything the tests print between the header and the
  Summary line is not judged, a run without its Summary line is an error, and
  error: test run failed and error: command … exited with code N are derivatives
  like error: could not compile; error: no tests to run is a root. Third, a log
  that names no test no longer says passed 0: the digest command and the failure
  display of a gate step print the counts only when the log names a test, and
  the verdict of a clean log is DIGEST OK (no errors) instead of DIGEST OK (no
  errors; 0 passed); the JSON fields of the digest are unchanged. Fourth, cargo
  dacc run <test|clippy|check|build|doc|nextest>: the closed list grows by one
  word; nextest starts cargo nextest run --cargo-message-format=json [args]
  right after run, never another nextest subcommand (a word after the verb is a
  test-name filter); without cargo-nextest answering --version the run is
  refused with the new code run-nextest-missing, exit 2, before cargo metadata
  and before a log is made, and the fix line says cargo install --locked
  cargo-nextest; before the first -- the arguments --cargo-message-format (the
  runner fixes it), --config-file and --tool-config-file (nextest configuration
  from outside the tree, whose setup and wrapper scripts start programs),
  --archive-file, --binaries-metadata and --cargo-metadata (test binaries not
  built from the tree by this run), --debugger and --tracer (a program of the
  caller around the test) are refused with run-arg-refused for this verb,
  besides the ones refused for every verb; the counts of tests, no test ran and
  data.tests_ran work for nextest as for test, where a run with everything
  skipped is a run in which no test ran; the invariant i-run-closed-verbs and
  its test hold the sixth word and the second command word run; the directives
  of agents (AGENTS.md) name the new verb and forms`: nothing to do: digest and
  run are new commands. A project that tests with nextest calls cargo dacc run
  nextest [args] (cargo install --locked cargo-nextest first; without it the run
  is refused with run-nextest-missing, exit 2) and reads the digest instead of
  filtering the output. cargo dacc digest <log> reads a log of cargo nextest run
  (the quiet profile included) and of --message-format=short: a failed test is
  named once as binary and test, a TIMEOUT or a signal by its cause. The counts
  line appears only when the log names a test; data.digest.passed and ignored
  keep their places with 0. cargo dacc emit all refreshes AGENTS.md; see
  adr-2026-071, adr-2026-073
- `a new command, cargo dacc digest <file|directory> [--format json], reads an
  existing cargo log — a saved --message-format=json run, a gate step log, a CI
  log — and runs nothing (decision 71, the reader half; the gate integration is
  a separate work): the log is parsed structurally in one pass, both as JSON
  object lines (compiler-message with level, code, spans and rendered, mixed
  with the raw libtest output cargo puts in the same stream) and as plain text
  (the error[…]/warning: heads of a gate or CI log with the --> span that
  follows); each distinct error appears once with its code, primary span (file,
  line, column) and head, repeats and derivatives fold into a count (a
  derivative such as could not compile or test failed, to rerun folds only while
  the log names a root cause, an error or a failed test; with none it is itself
  reported as the error, so a trimmed log or a test binary killed by a signal is
  never read as clean; a libtest run that ends without its test result: summary
  is an error of its own, a summary counting N failed names the failure even
  when no FAILED line is shown, and build-finished with success:false is a
  failed build, folded like any derivative), warnings come by code with counts,
  failed tests come by name with the panic place and the first lines of the
  panic message, passed and ignored tests come as counts taken from the test
  result: summaries when present; the source: line names the read path and the
  exact suppressed count is always printed — a digest without them is refused by
  form, never silent truncation; the verdict line is DIGEST OK (no errors; N
  passed) or DIGEST FAILED: <summary>, the exit code is 0 when the log names no
  errors and no failed tests, 1 when it does (the refusal code digest-failed
  names what the log holds), 2 for a bad usage, an unreadable path or a
  non-empty file with no recognized structure, judged per file and never folded
  into a clean verdict by a recognized neighbour in a directory, where cargo
  status lines such as Compiling and Finished and the running N tests header
  count as structure (usage, format-invalid, file-not-read,
  digest-not-understood); with --format json the last line is a dacc-outcome
  whose data.digest is a dacc-digest object with the keys schema, ok, files,
  source, lines, errors, warnings, messages.errors[], messages.warnings[] (code,
  file, line, column, head, count), failed_tests, failed[] (name, place,
  detail), passed, ignored, suppressed, unread[] (the files read but not
  understood, named when a failure is already reported); the reader is
  line-based and names its limits in the module documentation and the README:
  inside a libtest run every diagnostic is test output, including what a test
  started with inherited stdio and what a foreign process writes into the same
  log, while ANSI colours, progress-bar repaints and CI time prefixes are
  stripped before parsing; a directory argument is read recursively, regular
  files in path order, all logs fold into one digest; the command works in any
  cargo tree with no registry and no git, it is read-only and instant (cost
  class instant); the JSON lines are parsed by a minimal own parser in the
  spirit of json.rs — no new dependencies (decisions 13 and 14); a line starting
  with { counts as a cargo message only when it parses as a JSON object with a
  reason field — a test printing JSON to its stdout is indistinguishable, the
  boundary is named in the module documentation; AGENTS.md gains a line naming
  the command`: nothing to do: a new read-only command. cargo dacc digest
  <file|directory> [--format json] reads a saved cargo log
  (--message-format=json lines, the plain text of a gate or CI log) and runs
  nothing: each distinct error once with its code and span, failed tests by name
  with the panic place, passed and ignored counts, the exact suppressed count
  and the source path. Exit 0 when the log names no error and no failed test, 1
  when it does (digest-failed), 2 for bad usage or a file with no recognized
  structure. With --format json the last line is a dacc-outcome whose
  data.digest is the dacc-digest object. Scripts that grep raw logs keep
  working. cargo dacc emit all refreshes AGENTS.md; see adr-2026-071
- `three public additions: dacc_knowledge::DocStatus::name() and
  dacc_work::WorkState::name() return the lowercase name a status or a work
  state has in the output of the access commands and the roadmap (draft, active,
  deprecated, superseded; planned, started, landed, abandoned), and
  dacc_journal::format::is_full_object_id(text) tells whether a text is a full
  git object id (40 or 64 lowercase hexadecimal digits)`: nothing is required:
  the additions break no code. Code that keeps its own match from DocStatus or
  WorkState to a name can call DocStatus::name() or WorkState::name() instead
  (LandedFromHistory is named landed, SupersededBy is named superseded, as in
  the output of the tool); code that checks a full object id by hand can call
  dacc_journal::format::is_full_object_id
- `cargo dacc emit all regenerates everything generated, as its name says:
  AGENTS.md, the workspace snapshot, the rule projections and the upgrade-notes
  blocks of CHANGELOG.md, then the regen_command of dacc.toml, with the same
  generators that commit and work done call; it names each changed file and the
  number of unchanged ones, a failing step is a refusal with the new code
  regen-failed, and emit all --check compares the same files at once without
  writing and without running regen_command`: nothing to do: the command now
  does what its name says. cargo dacc emit all also writes doc/workspace.tsv,
  the rule projections and the upgrade-notes blocks of CHANGELOG.md when the
  project has them, and runs regen_command; a file the project never had is not
  created (emit workspace and emit rules create them) and the answer names it.
  Unlike in commit, a failing generator or regen_command is a refusal with the
  code regen-failed, and what was written stays. emit all --check names every
  stale file at once with the code of the first, writes nothing and does not run
  regen_command, because a foreign command may write files. The answers changed:
  emit all prints regenerated: <path> per file and emit all: N changed, M
  unchanged instead of AGENTS.md written, and --check starts with emit all
  --check: fresh: <files> instead of AGENTS.md is fresh; a script that matches
  the old lines adapts
- `the binding of a review to the reviewed tree no longer counts a raised exact
  doctest_floor as a divergence: when dacc.toml of the landing commit equals
  dacc.toml of the reviewed commit in every parsed value except doctest_floor,
  and the floor is higher, the review still binds (work done raises the floor
  itself when more attacks pass, after the reviewer read the commit); any other
  change of dacc.toml, a lowered or first-set floor and an unreadable file stay
  a divergence and are refused with review-stale`: nothing to change in a
  project; a work that adds attack doctests and lands through cargo dacc work
  done on a bound review no longer needs a second review for the floor raise,
  and a landing that changes dacc.toml in any other way still needs a review
  that names a commit with that change
- `a rule! record can forbid a token pattern: dacc_rules::Measure has a new
  variant ForbiddenPattern { pattern, scope, production_only }, judged by
  check_crate!() on lexer tokens outside comments and string literals in the
  files of a path-glob scope, with known debt as the number of occurrences per
  file; dacc_rules::Measure is now the registry form of the generic
  dacc_rules::MeasureOf<S> (still Copy, strings are 'static), the form of a
  parsed dacc.rules is dacc_rules::MeasureBuf, dacc_rules::Rule::measure is a
  MeasureBuf and Measure::parse is MeasureBuf::parse; the dacc.rules projection
  takes flag, text and list parameters with escapes (a projection without the
  new measure is read and written byte for byte as before); the ratchet gains
  the knobs scope narrowed, scope changed, pattern changed and production_only
  enabled; the gate step rules refuses a rule whose scope matches no file the
  rule scans in any member with the new code rule-scope-empty, and
  dacc_rules::Verdict gains the field scope_files`: to forbid a pattern create
  doc/rule/r-<name>.rs: dacc_work::rule!("r-no-env", origin:
  crate::adr::adr_..., measure: dacc_rules::Measure::ForbiddenPattern { pattern:
  "std::env::var", scope: &["src/**", "!src/settings/**"], production_only: true
  }, known: &[dacc_work::Known { path: "crates/x/src/a.rs", measure: 211,
  discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_a) }]) and
  run cargo dacc emit rules. The pattern is lexed like Rust (no wildcards);
  known counts occurrences per file, more or fewer is an error. The scope is
  path globs from each member's crate directory (one include at least, a leading
  ! excludes); a scope that matches no file in any member is refused by the gate
  (rule-scope-empty). Narrowing the scope, a pattern that is not a part of the
  old one, production_only on and a raised count need a Dacc-Loosen trailer.
  Rust API: u-1-1-0-rules-api; adr-2026-068
- `a gate step refusal shows the digest of decision 71 instead of a window of
  lines, and the gate steps that run rustc write structured logs`: nothing to
  change in a project that only reads the gate's verdict. The gate now passes
  --message-format=json to clippy, test, doc, the minimum-version check and the
  journal check, so their logs in target/gate (clippy.log, test.log, doc.log,
  msrv-check.log, journal-check.log) are JSON lines mixed with libtest text: a
  script or CI step that greps them for error lines reads cargo dacc digest
  <log> instead (each distinct error once with its code, span and head, failed
  tests with the panic place, the exact suppressed count). The gate prints the
  same digest when such a step fails. attacks.log, msrv-attacks.log, cargo fmt
  --check, cargo deny and gate_command are unchanged; see adr-2026-071
- `the test step of the gate runs cargo nextest run instead of cargo test, and
  the gate refuses when cargo-nextest is not installed (decision 74, work
  w-gate-nextest)`: a project without its own gate_command (the command replaces
  the cargo steps) installs cargo-nextest 0.9.123 or newer before the first gate
  run (older ones refuse on --cargo-message-format): cargo install --locked
  cargo-nextest. Without it the gate refuses with start-error, exit 2, before
  fmt and clippy, and does not fall back to cargo test. The test step is cargo
  nextest run --all-targets; .config/nextest.toml applies, but the step pins
  retries 0, profile default and no fail-fast. Doctests, the error-code probe,
  the minimum-version build and --red-before keep cargo test. test.log is now
  cargo's JSON mixed with nextest output: read it with cargo dacc digest <log>.
  Tests that share a port or a directory need a test group with max-threads = 1,
  not retries. A harness = false target must answer --list (criterion does) or
  the project sets gate_command; adr-2026-074
- `the pre-commit hook gives a commit whose paths are all registry records (the
  adr, rfc, thrust, slice, work, review, limitation, obligation, upgrade, intake
  and invariant records, the journal, CHANGELOG.md, AGENTS.md and the
  derived_paths of dacc.toml) a shorter records tier of the gate, which runs the
  steps of form and freshness, formatting, and clippy, nextest and doc of the
  registry crate and of the workspace crates that depend on it, and neither the
  code probe nor the attacks, so a commit of records stops waiting for the
  checks of code that it did not change; the verdict names the tier (GATE OK
  (records tier: N of M; checked: ...), and tier and packages in JSON), while
  every other path, a first commit, a merge, a project with gate_command, a
  journal that adds a landing, the new flag --commit-tier of cargo dacc commit
  and cargo dacc gate and the variable DACC_COMMIT_TIER keep the commit tier,
  landing and CI run the full tier as before, and the proof of a records-tier
  commit is kept in its own file, dacc-proofs/records/<hash>, which only a
  records-tier commit reads and an older cargo-dacc never sees`: nothing to
  change to keep the old cost: a project with gate_command and a registry that
  is not a workspace member already keep the commit tier; otherwise a commit of
  records now tests only the registry crate and the crates that depend on it
  through Cargo, so a crate that reads registry files without that dependency is
  not tested by such a commit: add the dependency, or commit with cargo dacc
  commit --commit-tier (DACC_COMMIT_TIER=1 for a plain git commit);
  derived_paths widens the records tier, so list only generated files that are
  not code there; keep gate --full in CI
- `a gate run on the working tree (cargo dacc gate without a tree argument, or
  with the repository root named) builds in its own directory target/gate-tree,
  and the directories of its steps are target/gate-tree-<step> (attacks, msrv,
  msrv-probe, msrv-attacks), while the commit tree that the pre-commit hook
  exports stays in target/gate and the landing tree of work land in
  target/gate-land; an explicit --build <suffix> still names the directory and
  wins over the choice by tree; the lock of a build directory (gate.lock in it)
  is the directory's own, so a gate run on the working tree no longer makes the
  hook wait and the hook no longer makes it wait; before, the working tree and
  the hook tree shared target/gate, the unit hash of a path package does not
  depend on where its tree lies, and cargo judged a unit fresh by the
  modification times of the files of the tree being checked against the build of
  the other tree, so the hook gate ran the tests on the binary of the working
  tree: a commit tree whose test fails on an honest build passed after a green
  run on the working tree (a false pass), and a green commit tree failed on a
  red test that existed only in the working tree (a false refusal; the case of
  2026-11-02 was twenty tests that expected the text of the new code and ran
  against an old binary until cargo clean -p cleared the directory)`: nothing to
  change in a project that only reads the gate's verdict. A gate run on the
  working tree (cargo dacc gate without a tree argument) now builds in
  target/gate-tree (and target/gate-tree-attacks; the full tier adds -msrv,
  -msrv-probe, -msrv-attacks), while the pre-commit hook keeps target/gate and
  work land target/gate-land; --build <suffix> still wins. A script or CI step
  that reads the step logs of a working-tree run (fmt.log, clippy.log, test.log,
  doc.log, attacks.log, probe.log, project.log, msrv-check.log,
  journal-check.log) reads them in target/gate-tree; the logs of the hook run
  stay in target/gate, cargo dacc run logs in <target dir>/dacc-run. The first
  run builds from scratch and takes disk of its own: rm -rf target/gate-tree
  target/gate-tree-* frees it, and rm -rf target/gate drops a cache an earlier
  version dirtied. Nothing is added to .gitignore
- `the gate step journal judges a new landed event with evidence = "history":
  until now such an event, written into the journal by hand, passed the whole
  gate without a right of landing, an independent review or any proof, because
  the landing recheck exempts a restoration from history; the gate now takes a
  new one only in the form cargo dacc journal import writes it and otherwise
  refuses with the code history-evidence-invalid, naming the journal entry and
  the reason, and a fix line`: nothing to change in a project that restores its
  past with cargo dacc journal import before it works through the journal: both
  --land <work> and --land <work>=<commit> pass. The gate step journal now
  refuses a NEW landed event with evidence = "history" written by hand
  (history-evidence-invalid). A restoration is accepted only in the form the
  import writes: (1) a commit of the journal alone (journal.toml, the former
  journal directory, derived_paths), not a merge; (2) the work has no other
  event; (3) the named commit exists, lies before the commit that records it,
  and carries no work trailer or this work's; (4) it and every commit with the
  work's trailer predate the first commit whose journal holds an event. A work
  done after the journal began is landed with work next and work done, or work
  land <w-slug> --commit <revision>. Events already in the base are not judged
- `dacc_work::IntakeOutcome has two new variants, Answered { by: KnowledgeRef }
  and Noted { reason }, and dacc_work gains KnowledgeRef (Adr(AdrRef) |
  Rfc(RfcRef) | Invariant(InvariantRef)): an intake is answered by a decision, a
  specification or an invariant, and an observation that needs no action is
  noted; both are closed outcomes`: no action beyond the `_` arm that
  u-1-1-0-record-form asks for every match on IntakeOutcome: it gains Answered {
  by: KnowledgeRef } and Noted { reason }, and dacc_work gains KnowledgeRef (Adr
  | Rfc | Invariant). To use them: an intake that a decision, a specification or
  an invariant answers closes as IntakeOutcome::Answered { by:
  KnowledgeRef::Adr(crate::adr::adr_...) } (with use dacc_work::KnowledgeRef;
  Rfc and Invariant likewise) instead of Rejected with the answer in the text;
  DecidedBy stays; keep Rejected for what was refused. An observation that needs
  no action closes as IntakeOutcome::Noted { reason: NonEmptyStr::new("...") },
  only for IntakeKind::Observation (any other kind does not compile, E0080).
  Both are closed outcomes: the gate, status and the loosening knob treat them
  as not open; the due date stays mandatory (intake-expired); see adr-2026-069
- `a limitation! record can be accepted with a reason: the optional status field
  (status: LimitationStatus::Accepted(NonEmptyStr::new("...")), written in the
  section after a semicolon) makes the limitation need no Divergence work and
  hold no slice; an accepted limitation together with a live Divergence work
  that names it does not build and the error names the limitation, while a
  dropped work does not get in the way; cargo dacc status names the number of
  accepted limitations, and cargo dacc ls limitation shows the status accepted
  and the reason`: nothing to change: a limitation without the section is live
  and still needs a Divergence work. To record one the project knowingly will
  not fix, without a stub work, add the section: limitation!("l-x", title: ...,
  violated: ...; status: LimitationStatus::Accepted(NonEmptyStr::new("why it is
  not fixed"))); — use dacc_work::LimitationStatus with the layer crates,
  dacc::LimitationStatus on the facade. Drop the stub Divergence work and add
  the section: a dropped work does not get in the way, a planned or started one
  makes the build refuse, naming the limitation (accepted or declared by a live
  work, not both). The reason stays visible in cargo dacc status and ls
  limitation --status accepted; nothing checks that it makes sense. A fixed
  limitation is marked Resolved, not accepted; see u-1-1-0-limitation-status.
  See adr-2026-078
- `a limitation! record has a life cycle: the optional status field (status:
  LimitationStatus::Live, LimitationStatus::Accepted(NonEmptyStr) or
  LimitationStatus::Resolved(WorkRef), default Live) is the one state of the
  record, Resolved names the work that removed the divergence, and cargo dacc ls
  limitation shows the three states. The registry build judges the state against
  the journal, one assertion per limitation, and refuses: Live when a declaring
  Divergence work has landed and none is planned or started; Resolved(w) when w
  has not landed, was abandoned, or is neither a Divergence work naming the
  limitation nor a Defect; and Resolved(w) while a declaring Divergence work is
  planned or started (the record stays Live until it lands or is dropped; the
  interim form of this release built it). A Defect has no field naming the
  limitation, so the build does not check that a landed Defect belongs to it.
  Live with no declaring work, or only dropped ones, is not refused by this
  check`: for every live limitation (no section or status:
  LimitationStatus::Live) with a landed declaring Divergence work and none in
  flight, add the section naming the work that removed it: limitation!("l-x",
  title: ..., violated: ...; status:
  LimitationStatus::Resolved(crate::work::w_fix_x)); —
  dacc_work::LimitationStatus with the layers, dacc::LimitationStatus on the
  facade. Name a landed work of the Divergence or Defect origin (a red-before
  proof was required; nothing checks that the test was sufficient, or that a
  Defect belongs to the limitation). A work landed before the journal has no
  events, counts as planned, and its stale record builds silently: record the
  landing first, cargo dacc journal import --work <basis> --land <w>, then mark
  it. One still waiting for work stays Live; one never to be fixed is Accepted
  (u-1-1-0-limitation-accepted). See adr-2026-078
- `a rule! record can require every member of the workspace snapshot to inherit
  the workspace lints: dacc_rules::Measure has a new variant LintsInherited, a
  graph measure with no parameters and no scope (the measure in dacc.rules is
  lints-inherited, with an empty parameter field), judged by the scan of the
  registry from doc/workspace.tsv when the registry crate is compiled, not by
  check_crate!() and not by the gate step rules: for each member the scan
  generates const _: () =
  assert!(dacc_work::lints_inherited_or_known(&r_<name>::RULE, "<member
  dir>/Cargo.toml", dacc_work::Lints::<Workspace|Own|Absent>), "<message>"), so
  a member whose lints= is own or none, and whose manifest is not recorded as
  known debt, breaks the build of the registry crate with error E0080 and a
  message that names the rule, the member, its lints= value and the manifest;
  new public API: dacc_work::Lints, dacc_work::lints_inherited_or_known and
  dacc_work::lints_known_still_needed (const functions over a rule record and
  the facts of one member), dacc_rules::MeasureOf::is_graph and the module
  dacc_work::graph_attacks; known debt of a graph rule names the manifest of a
  member, a path from the workspace root (crates/x/Cargo.toml, Cargo.toml for a
  member in the root), with the measure 1, under the same two-way ratchet as the
  other measures: a member that does not inherit the lints and has no entry
  breaks the build, a member that now inherits the lints and still has an entry
  breaks it too (a stale entry), and the entry of another member excuses
  nothing; a path that is not the manifest of a member of the snapshot and a
  measure other than 1 are refused when the record is scanned; a graph rule
  needs doc/workspace.tsv: a registry that has such a rule and no snapshot, or a
  snapshot with no members, is refused instead of passing an empty check; a
  registry without graph rules does not need the snapshot; check_crate skips
  rules with a graph measure (the crate sees only itself) and ignores their rows
  of dacc.allow, which stand in the dacc.allow of the member, with the path
  Cargo.toml, so Verdict::scope_files has no entry for them and the gate step
  rules never reports rule-scope-empty for them; removing a graph rule from
  dacc.rules and adding a row to dacc.allow are the existing loosening knobs
  (dacc.rules rule removed, dacc.allow entry added), adding the rule and
  removing a row are free; the scan no longer reads a snapshot of the 1.0.0
  format: a dependency in deps= without a kind (dacc-core instead of
  dacc-core:normal) is refused when the registry is built, with the new variant
  dacc_scan::ScanError::StaleSnapshot and the fix cargo dacc emit workspace
  (u-1-1-0-snapshot-dep-kinds promised that the scan still read the old form;
  that is no longer so), and a value of lints= other than workspace, own, none
  and a value of build= other than yes, no are refused as well`: to require the
  workspace lints create doc/rule/r-<name>.rs:
  dacc_work::rule!("r-lints-inherited", origin: crate::adr::adr_..., measure:
  dacc_rules::Measure::LintsInherited, known: &[]) and run cargo dacc emit
  rules; the rule needs doc/workspace.tsv (cargo dacc emit workspace first). It
  reads lints= of the snapshot (workspace, own, none), not the manifest: a
  member whose lints= is not workspace and whose manifest is not known debt
  breaks the build of the registry crate with E0080; fix it with [lints]
  workspace = true and a regenerated snapshot, or record the manifest as known
  debt (dacc_work::Known { path: "crates/x/Cargo.toml", measure: 1, discharge:
  ... }; the entry goes in the commit that fixes the member: a stale entry
  breaks the build). A snapshot of the 1.0.0 format is refused by the build: see
  u-1-1-0-snapshot-dep-kinds; adr-2026-068
- `a rule! record can require a marker comment near a token pattern:
  dacc_rules::Measure has a new variant MarkerNear { pattern, marker, window,
  scope, production_only }, judged by check_crate!() in the files of a path-glob
  scope: every occurrence of the token pattern needs a comment that holds the
  marker text within window lines before or after the occurrence, with known
  debt as the number of unmarked occurrences per file under the same two-way
  ratchet as ForbiddenPattern; dacc_rules::Ty has a new variant Count, a
  canonical decimal number whose zero is a value (the window), next to Num, a
  limit whose zero a rule! record refuses; the dacc.rules projection gains the
  measure marker-near with the parameters pattern, marker, window, scope and
  production_only (a projection without the new measure is read and written byte
  for byte as before, and an older tool refuses a dacc.rules with it as an
  unknown measure); the ratchet gains the knobs window widened and marker
  changed besides the knobs pattern changed, scope narrowed, scope changed and
  production_only enabled that MarkerNear shares with ForbiddenPattern; the gate
  step rules refuses a MarkerNear rule whose scope matches no file in any member
  with rule-scope-empty, like a ForbiddenPattern rule`: to require a marker
  comment near a pattern create doc/rule/r-<name>.rs:
  dacc_work::rule!("r-unsafe-safety", origin: crate::adr::adr_..., measure:
  dacc_rules::Measure::MarkerNear { pattern: "unsafe {", marker: "SAFETY:",
  window: 2, scope: &["src/**"], production_only: true }, known: &[]) and run
  cargo dacc emit rules. Pattern, scope, production_only and known are those of
  ForbiddenPattern; known counts the unmarked occurrences per file. The marker
  is a substring of the comment text without its delimiters, compared exactly:
  write SAFETY:, not // SAFETY:. A marker within window lines of the occurrence
  counts (window 0 is the lines of the occurrence). Widening the window, a
  marker that does not contain the old one, narrowing the scope, a pattern that
  is not a part of the old one, production_only on and a raised count need a
  Dacc-Loosen trailer. Rust API: u-1-1-0-rules-api; adr-2026-068
- `the members of a rule are name patterns, * for any substring, ? for one
  character and a leading ! for an exclusion, and every element must select a
  member of the workspace snapshot or the registry scan refuses the rule`: write
  members as name patterns: members: &["*", "!engine-*"] is every member but the
  engine crates and members: &["engine-*"] only the engine crates, so a crate
  added later falls under the rule without touching the record; * is any
  substring (empty too), ? is one character, a leading ! excludes (the exclusion
  wins, the order does not matter), the name is matched whole, at least one
  include is needed, ** [ { / a space and a late ! are refused, a name without
  signs means what it meant; the registry scan refuses an element that selects
  no member of doc/workspace.tsv, an exclusion that removes no selected member
  and a list that leaves no member; members are compared by text: a removed
  include or an added exclusion is members narrowed, a rewritten pattern or one
  plain name replaced by another is members changed; dacc_rules gains
  members_fault
- `cargo dacc metrics takes --since <revision|YYYY-MM-DD> and its answer names
  the window: the text output gains a first line "window: whole history, N
  commits" (with --since: "window: since <short hash> (<committer day>), N
  commits" or "window: since <day>, N commits", and a second line "window
  applies to: …; not to: …"), the flow object of the JSON outcome (data.flow)
  gains the key window right after schema, always present, an object with the
  keys mode (whole, rev or date), since, commit, day, commits and applies_to,
  the usage line of metrics gains [--since <revision|YYYY-MM-DD>], and the code
  since-invalid is new (a --since value that is neither a commit in the history
  of HEAD nor a calendar date; exit code 2)`: nothing to change in a consumer
  that reads data.flow by key name and the text output by line prefix. A
  consumer with a closed schema of data.flow adds the key window (an object with
  mode, since, commit, day, commits, applies_to), and one that takes the first
  line of the text output for the commits line skips the line that starts with
  window:. New: cargo dacc metrics --since <revision|YYYY-MM-DD> restricts
  landings by executor, commits per work, the service-commit share and cycle
  time to the commits after the revision (itself outside; a commit in the
  history of HEAD) or on and after the committer day, read in the timezone of
  the commit; any other value is a revision; a bad one is refused with
  since-invalid, exit 2. Without --since the numbers are those of before
- `the minimum supported Rust version is 1.99.1`: build with Rust 1.99.1 or
  newer: the DACC crates declare rust-version = 1.99.1, and cargo refuses to
  build a crate whose rust-version is above the active rustc (a consumer on
  1.99.0 runs rustup toolchain install 1.99.1, or builds at their own risk with
  --ignore-rust-version). A project that uses DACC sets rust-version = "1.99.1"
  in its workspace Cargo.toml, because the gate's minimum-version tier checks
  the project on its own rust-version and refuses it on 1.99.0 once a DACC crate
  requires 1.99.1, and sets channel = "1.99.1" in its rust-toolchain.toml and in
  the toolchain of its CI job
- `a rule! record can forbid numbered part files: dacc_rules::Measure has a new
  variant NoNumberedParts with no parameters (the measure in dacc.rules is
  no-numbered-parts, with an empty parameter field), judged by check_crate!()
  and the gate step rules like the other file measures: a file named part_<one
  or more ASCII digits>.rs (part_01.rs, part_7.rs) is a violation of measure 1
  with the message numbered part file `part_<digits>.rs`, in any directory the
  rule sees; NoPartFiles keeps its meaning (part_<one letter>.rs and nothing
  else), so a numbered part is judged by the new measure alone and a project
  that has a no-part-files rule is not changed; the directory where numbered
  parts are legal is not a parameter of the measure but an exclusion in the
  scope of the rule (the reach of a rule since the work w-rule-scope), the
  measure takes the reach keys members and scope like FileLines, FileBytes,
  NoModRs, NoPartFiles and TestLocality; the glob language is unchanged (*
  inside a segment, a ** segment is zero or more segments, a leading !
  excludes); known debt is 1 per file under the same two-way ratchet as
  NoPartFiles, and an entry for a file in an excluded directory is refused like
  an entry for a file the rule does not scan; a projection without the new
  measure is read and written byte for byte as before, and an older tool refuses
  a dacc.rules with it as an unknown measure; the ratchet gains no knob of its
  own: adding an allowed directory is the existing knob scope narrowed (an added
  exclusion), a rewritten glob is scope changed, a change of the measure kind is
  measure changed, and a removed rule is rule removed; dacc_rules::MeasureOf
  gains the variant NoNumberedParts, so an exhaustive match on it needs an arm`:
  to forbid numbered part files (part_01.rs, part_7.rs) create
  doc/rule/r-<name>.rs: dacc_work::rule!("r-no-numbered-parts", origin:
  crate::adr::adr_..., measure: dacc_rules::Measure::NoNumberedParts, known:
  &[]) and run cargo dacc emit rules; keep r-no-part-files beside it, because
  NoPartFiles judges part_<letter>.rs only. To allow numbered parts in one
  family of directories add scope as the last field: scope: &["**",
  "!**/*_hardening_tests/**"] (an include glob is required, hence **); the
  exclusion stands in this rule only. The measure takes the reach keys members
  and scope. known is 1 per file and never names a file under an excluded
  directory. Adding an exclusion narrows the rule (scope narrowed) and needs a
  Dacc-Loosen trailer; removing one is free. Rust API: see u-1-1-0-rules-api;
  see adr-2026-068
- `a pattern of ForbiddenPattern, MarkerNear and PatternInventory takes
  alternatives separated by |, and the code sign | is written \|`: to forbid
  several spellings with one rule write alternatives separated by | in the
  pattern of ForbiddenPattern, MarkerNear or PatternInventory: pattern:
  ".unwrap( | .expect(". There are no groups: a bare | always separates
  alternatives of the whole pattern, so write the path in every alternative
  (pilot_a::A | pilot_a::B). At one position the longest alternative wins,
  matches never overlap, the order is free. The code sign | is written \| (a raw
  string r"a \|\| b" in a rule! record, or "a \\|\\| b"). Refused: an empty
  alternative, the same alternative twice, a backslash followed by anything but
  |. The ratchet (Dacc-Loosen trailer) charges for a dropped alternative that no
  remaining one covers and for a new alternative that contains an old one or
  overlaps it at an end; any other added alternative, a reorder and an ordinary
  narrowing are free; adr-2026-070
- `a pattern of ForbiddenPattern, MarkerNear and PatternInventory takes a
  bounded gap ..N between two parts: from 0 to N tokens of any kind in one
  statement, N from 1 to 64`: to find a call and a later token in the same
  statement write a gap between two parts of the pattern, pattern: load ( ) ..12
  . ok ( ) or assert ! ( ..32 . is_ok ( ) ) ; a gap skips from 0 to N tokens of
  any kind and is written as two dots and a plain decimal number right after
  them, N from 1 to 64 (..0, ..65, ..08, ..0x8, ..8u8, ..8.5, ..1_0 and ...8 are
  refused with the reason; .. 8 with a space stays the code sign); it stands
  between two parts, never first or last, at most four to an alternative; the
  skipped tokens hold no ; and are balanced in ( ) [ ] { }, so a gap never
  leaves the group it began in; the shortest occurrence counts, and under
  production_only skipped tokens in test code spoil the occurrence; the ratchet
  charges for any change of a gap (pattern changed), as a longer gap takes the
  position of the old occurrence; RequiredAttr takes no gap; nothing to migrate
- `a rule! record can pin the occurrences of a token pattern against an
  inventory: dacc_rules::Measure has a new variant PatternInventory { pattern,
  scope, production_only, mode }, judged by check_crate!() in every member: the
  occurrences of the pattern in each file of the scope (found by the same judge
  as ForbiddenPattern: token pattern outside comments and strings, path-glob
  scope, production_only) are compared with the count pinned for that file; mode
  "exact" requires equality both ways (a new occurrence, a removed one, a pinned
  file that no longer has any, a pinned file the rule does not scan, and an
  occurrence in a file without a pin are all errors), mode "ratchet-down" only
  forbids growth (fewer occurrences than pinned is not an error and there is no
  stale entry); the pins are not known debt: a rule! record gains an optional
  field inventory: &[("crates/x/src/a.rs", 3), ...] written last, after known
  (dacc_work::Rule has a new field inventory, and the rule! macro fills it with
  an empty list when the record has none), a pin has no discharge, is not
  counted in debt_capacity and is refused on any measure but PatternInventory,
  while known debt is refused on a PatternInventory rule; cargo dacc emit rules
  writes the pins into the dacc.allow of the member whose directory is the
  longest prefix of the path, with the word inventory in the discharge column,
  and the dacc.rules projection gains the measure pattern-inventory with the
  four parameters pattern, scope, production_only and mode (the pins are not in
  dacc.rules, because their paths are relative to a member and dacc.rules is
  shared; a projection without the new measure is read and written byte for byte
  as before, and an older tool refuses a dacc.rules with it as an unknown
  measure); the measure has a scope, so dacc_rules::MeasureOf::scope returns
  Some for it, dacc_rules::Verdict::scope_files counts it and the gate step
  rules refuses a scope that matches no file with rule-scope-empty in both
  modes; the ratchet gains the knob mode relaxed (exact to ratchet-down) besides
  the existing dacc.allow knobs, which already name a raised pin and a new
  pinned file, and the existing knobs of a pattern scope: a narrower scope (the
  knobs scope narrowed and scope changed), a pattern that catches less,
  production_only turned on`: to pin the occurrences of a pattern create
  doc/rule/r-<name>.rs: dacc_work::rule!("r-unsafe-inventory", origin:
  crate::adr::adr_..., measure: dacc_rules::Measure::PatternInventory { pattern:
  "unsafe {", scope: &["src/**"], production_only: true, mode: "exact" }, known:
  &[], inventory: &[("crates/x/src/ffi.rs", 3)]) and run cargo dacc emit rules.
  inventory is written last, after origin, measure and known; a pin is a path
  from the workspace root and a positive count; pins are not known debt (known
  stays empty). Mode "exact" fails on more or fewer occurrences and on a file
  without a pin; "ratchet-down" only on growth. Pattern, scope and
  production_only are those of ForbiddenPattern. A raised or new pin, exact to
  ratchet-down, narrowing the scope and a pattern that is not a part of the old
  one need a Dacc-Loosen trailer. Rust API: u-1-1-0-rules-api; adr-2026-070
- `a pattern of ForbiddenPattern, MarkerNear and PatternInventory takes a string
  in quotes as an atom that matches the value of a string literal: exact,
  "text"* by its start, i"text" without regard to ASCII case`: to match the
  value of a string literal write the string in quotes as one element of a
  pattern of ForbiddenPattern, MarkerNear or PatternInventory: "text" is the
  exact value, "text"* a value that starts with the text (the star right after
  the closing quote), i"text" ignores ASCII case, i"text"* both; r"text" is the
  same atom. A space changes the meaning ("a" * is an atom and the sign *). The
  value is the expanded one, as the compiler sees it. In a rule! record write
  the quotes in a raw string: pattern: r#"( "PILOT_A_"* | , "PILOT_A_"*"# finds
  a call argument that starts with PILOT_A_. There is no search inside a string
  and no form "contains". Refused with the reason named: byte and C strings,
  characters and numbers, another identifier before a quote, a wrong escape, the
  empty prefix ""* , i"" and a repeated alternative. adr-2026-070
- `a new command, cargo dacc init [--doc <directory>] [--dry-run] [--format
  json] (decision 75), starts DACC in a git tree: a registry crate on the facade
  dacc as a workspace member, dacc.toml, AGENTS.md, drafts of the first records,
  the profile of the owner and the command that lands the first work; and a
  registry directory that is missing, adr apart, now counts as empty, so no
  .gitkeep stub is needed; cargo dacc work new writes the record in the form of
  its registry`: nothing to change in a project that already keeps a registry:
  init refuses a tree that has dacc.toml or the registry directory. A registry
  with .gitkeep stubs builds as before, and a stub may be deleted: a missing
  directory other than adr is an empty one, while adr stays required and a
  registry without a decision is refused as before; the price is that a typo in
  the name of a registry directory (doc/invariants instead of doc/invariant)
  gives an empty kind of records and no error, because only adr is required and
  the rest is held by the links between records and the tests of the project.
  cargo dacc work new reads the manifest of the registry: a dacc-work dependency
  keeps the direct form byte for byte, a dacc dependency alone gets dacc::work!
  and use dacc::{...}, and a manifest it cannot read that way gets the direct
  form
- `the form of the records is frozen from 1.1: the required fields of a record
  macro stay the same within 1.x, a new field arrives as an optional one in a
  section after a semicolon, and the frozen sample examples/frozen-registry,
  built in every gate run, holds records of every kind in this form`: only Rust
  code outside the registry needs edits, your records build as before: a match
  on an enum of a record gets a `_` arm (Level, Identity, Discharge,
  InquiryOutcome, DebtDischarge, RulesEntry, IntakeKind, IntakeOutcome,
  KnowledgeRef, Breaking, InvariantStatus, Enforced, Reviewer, Reviewed,
  FindingState, BlastRadius, dacc_rules::Measure; WorkOrigin and DocStatus stay
  exhaustive), and a record built by a struct literal instead of its macro gets
  `optional: <Name>Optional::NONE` (Thrust, Slice, WorkItem, Obligation,
  Limitation, Upgrade, Conformance, AdmissionProfile, Component,
  ArchitectureDecision, DomainSpecification, Invariant, Review)
- `a registry can depend on the facade dacc alone and include everything the
  scan generates with one line, while the old form with the layer crates and the
  list of includes builds as before`: optional: the registry builds as before
  with the layer crates as dependencies and the list of include! lines. To take
  the new form: keep only dacc and chrono under dependencies and dacc under
  build-dependencies; in build.rs call dacc::emit_registry, then
  dacc::emit_markup, in place of the dacc_scan ones; in lib.rs replace the
  include! list with include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs")); in
  the records write dacc::work! and use dacc::{...} in place of dacc_work::work!
  and use dacc_core::{...}. The facade also exports doc_anchor, governed_by,
  Measure and KnowledgeRef. Sample: examples/frozen-facade
- `a rule! record can require an inner attribute in the crate root:
  dacc_rules::Measure has a new variant RequiredAttr { attr }, judged by
  check_crate!() on the root file of the crate (the file that holds the
  check_crate!() call; in the gate the root of the workspace snapshot): the root
  must contain an inner attribute equal to attr token for token, so a lint that
  the compiler or clippy judges stays switched on instead of being rewritten as
  a DACC check; the measure has no scope, so dacc_rules::MeasureOf::scope
  returns None for it, dacc_rules::Verdict::scope_files does not count it and
  the gate step rules never reports rule-scope-empty for it; known debt is 1 per
  root file under the same two-way ratchet as the other measures (a root without
  the attribute with an entry is debt, a root with the attribute and an entry is
  a stale entry, an entry for any other file is refused); the dacc.rules
  projection gains the measure required-attr with the single text parameter attr
  (commas inside the attribute are escaped like in any text parameter; a
  projection without the new measure is read and written byte for byte as
  before, and an older tool refuses a dacc.rules with it as an unknown measure);
  the ratchet gains the knob attr changed besides the existing dacc.allow knobs:
  a change of the attribute is a loosening in either direction, because no
  subsumption between attributes is decided, while the same tokens in another
  layout of spaces and line breaks are not a change; check_crate refuses a crate
  whose root file is not among the scanned sources when a RequiredAttr rule
  exists, instead of passing silently`: to require an attribute create
  doc/rule/r-<name>.rs: dacc_work::rule!("r-unwrap-deny", origin:
  crate::adr::adr_..., measure: dacc_rules::Measure::RequiredAttr { attr:
  "#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]" },
  known: &[dacc_work::Known { path: "crates/x/src/lib.rs", measure: 1,
  discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_deny_unwrap_x) }])
  and run cargo dacc emit rules. attr is one whole inner attribute #![...];
  write one record per attribute. The match is token for token on the top level
  of the root file (spaces, line breaks and comments do not matter); there is no
  subsumption: deny is not forbid, another order of lints is another attribute.
  known is 1 per root file (a path from the workspace root). Changing attr,
  removing the rule and adding a known entry need a Dacc-Loosen trailer. Rust
  API: see u-1-1-0-rules-api; see adr-2026-068
- `dacc.toml takes a new key, review_binding_through = "<commit hash>": the
  recheck of landings in the journal (gate --journal-only, pre-push, CI) does
  not judge the binding of a review to the tree (review-stale,
  review-not-durable) for a landing written into the journal up to that commit;
  every other check of the landing stays and a new landing is never forgiven;
  the key counts only when the commit that introduced it is landed by a profile
  holding the loosen right; introducing it or moving it forward is a loosening
  (a Dacc-Loosen trailer, not a signature), moving it back or dropping it is
  free; the executor of a landing is declared in the journal, not attested, and
  only loosen_requires_signature with signed commits attests it; it is meant for
  a project whose journal holds landings made by review snapshots (see
  u-1-1-0-review-durable)`: only if the recheck of your journal (pre-push, CI,
  gate --journal-only) names review-stale or review-not-durable for landings
  made before the upgrade; otherwise nothing to change. Set
  review_binding_through = "<hash>" in dacc.toml to the last commit before the
  upgrade (git rev-parse HEAD); commit it with the trailers Dacc-Work: <w-slug>
  and Dacc-Loosen: <reason>; the maintainer lands that work under a profile
  holding loosen: DACC_EXECUTOR=<maintainer> cargo dacc work done <w-slug> -m
  "<subject>" without paths. Until it is landed the recheck refuses as before
  and says why the boundary does not apply; after it, landings written up to the
  boundary pass, new ones are judged in full. The boundary names a commit before
  the commit that declares it. See adr-2026-080
- `a review! that names a commit outside the history of the landing commit is
  refused with the new code review-not-durable by work land, work done and the
  recheck of landings in the journal (gate --journal-only, pre-push, CI): a
  review snapshot (cargo dacc review snapshot, git stash create) is such a
  commit, a clone of the project never receives it; the order of the checks is:
  the commit exists (review-stale), it is in the history (review-not-durable),
  the trees agree (review-stale); work done without paths on a clean tree no
  longer refuses with no-paths-listed and lands a commit that carries only the
  journal and the regenerated files, cargo dacc commit without paths still
  refuses; the next: line of review snapshot and AGENTS.md say that the snapshot
  is for reading and cannot be landed; landings already in the journal whose
  review names a snapshot stay as they are: a clean clone refuses them, and the
  boundary that closes them is a separate decision of the owner`: commit the
  content of the work; have the review! name that commit (reviewed:
  Reviewed::Commit(CommitSha::new("<sha>")), the tree is the same); commit the
  record; land with cargo dacc work done <w-slug> -m "<subject>" without paths:
  it lands a commit that carries only the journal. A review snapshot is for
  reading and cannot be landed. After a rebase the review names the rebased
  commit: record it again. Landing judges the commits of the work (trailer
  Dacc-Work, reachable from the parent), not only the landing commit: the loosen
  right and the signature of a loosening, on the commit that loosens; RedBefore
  over all of them (red on the parent of the oldest, green on the landed tree),
  the test named exactly: journal red_before is <target>::<path> (lib::tests::f,
  <bin>::f), the older <file stem>::<fn> is still accepted. A work with no
  content is not landed without paths. See adr-2026-079
- `a new command, cargo dacc review snapshot <w-slug> [--format json], pins the
  working tree for the reviewer: it builds the tree of the working tree (tracked
  changes and deletions, plus untracked files, respecting .gitignore) in a
  temporary index of the git directory, commits it on top of HEAD without
  touching the real index, the working tree or the stash, and stores the commit
  under refs/dacc/reviewed/<w-slug> in the common git directory, so garbage
  collection keeps it (git stash create leaves a dangling commit that git gc
  --prune=now removes, and a review! naming it then goes review-stale through no
  fault of the code); it prints ref: <ref> -> <full sha> (parent <HEAD>), a
  next: line for the reviewer and the verdict SNAPSHOT OK <sha>, and with
  --format json one dacc-outcome whose data.snapshot carries work, ref, sha and
  parent; re-running replaces the ref; it refuses a work outside the plan, a
  finished work, a work claimed by another worktree, a repository without a
  commit at HEAD (snapshot-not-written) and a nested repository that HEAD does
  not hold (nested-repository); work land, work done and work drop delete
  refs/dacc/reviewed/<w-slug> after they succeed; cargo dacc status gains a
  section review snapshots (the JSON key review_snapshots in the answer and in
  more) that lists the works whose snapshot is pending and counts them in the
  items of the verdict; AGENTS.md gains a line naming the command`: nothing to
  do in a project that does not use the command. To bind a review to the
  unlanded work of an author, the author runs cargo dacc review snapshot
  <w-slug> [--format json] instead of git add -A && git stash create && git
  reset -q: it commits the working tree on top of HEAD without touching the
  index and keeps the commit under refs/dacc/reviewed/<w-slug>, which garbage
  collection does not remove; the reviewer reads git show <sha> and commits a
  review! with reviewed: Reviewed::Commit(CommitSha::new("<sha>")) before the
  landing commit. The ref is shared by the linked worktrees; work land, work
  done and work drop delete it, but a work finished otherwise (a journal import)
  leaves it: git update-ref -d refs/dacc/reviewed/<w-slug>. A script that reads
  dacc-status adds the key review_snapshots; cargo dacc emit all refreshes
  AGENTS.md
- `a rule gains a reach and the file measures gain a size in bytes:
  dacc_work::Rule has two new fields members and scope, dacc_rules::Rule has the
  same two fields (it is now #[non_exhaustive]: build it with Rule::new(id,
  measure) and the builders with_members and with_scope, not with a struct
  literal), and the rule! macro fills both with an empty list when the record
  has none, so a record written before stays as it was; members limits a rule to
  workspace members by package name (empty is every member) and works with every
  per-crate measure, scope selects the files of a measure that has no scope of
  its own (FileLines, FileBytes, NoModRs, NoPartFiles, TestLocality; empty is
  every file) with the same path globs and the same Scoped as ForbiddenPattern,
  MarkerNear and PatternInventory, whose scope stays a parameter of the measure;
  dacc_rules::Measure has a new variant FileBytes { limit } (projection name
  file-bytes, parameter limit): the size of the whole file in bytes;
  dacc_rules::check_member(member, crate_dir, root_file, rules, allow) is
  check_crate for a member with a known package name (check_crate stays and
  refuses a rule limited to members, because it does not know the member),
  check_crate! takes the member name from CARGO_PKG_NAME, and the gate takes it
  from the workspace snapshot; the dacc.rules projection takes the optional keys
  members and scope after the measure parameters (a projection without them is
  read and written byte for byte as before, and an older tool refuses the new
  keys as unknown parameters and the new measure as an unknown measure); the
  registry scan refuses a member that is not in the workspace snapshot
  doc/workspace.tsv, and a snapshot that is missing, with an error that names
  the rule file and the member; the ratchet gains the knobs members narrowed (a
  member is removed, or the rule goes from every member to a list) and, for the
  reach of a measure without a scope of its own, scope narrowed (a removed
  include glob or an added exclusion, or the rule goes from every file to a
  scope) and scope changed (a rewritten glob, a narrowing together with a
  widening), with the compare of the globs shared with the scope of the measures
  that have one, and limit raised for FileBytes; the gate step rules counts
  members and scope together in rule-scope-empty, and
  dacc_rules::Verdict::scope_files now holds every rule that has a scope or
  members, with 0 in a member where the rule does not apply`: to limit a rule to
  some crates add members as the last field of the record:
  dacc_work::rule!("r-no-pg", origin: crate::adr::adr_..., measure:
  dacc_rules::Measure::ForbiddenPattern { pattern: "PgPool", scope: &["src/**"],
  production_only: true }, known: &[], members: &["pilot-a-core"]) and run cargo
  dacc emit rules; a name that is not a package of doc/workspace.tsv stops the
  registry build, an empty list is refused. A measure without a scope of its own
  (FileLines, FileBytes, NoModRs, NoPartFiles, TestLocality) takes scope after
  members: scope: &["**", "!src/query/**"] (path globs, one include at least).
  Order of the optional fields: origin, measure, known, inventory, members,
  scope. New measure FileBytes { limit } counts the bytes of the file; known
  debt is its size. Narrowing members or scope and raising a FileBytes limit
  need a Dacc-Loosen trailer. Rust API: u-1-1-0-rules-api
- `a rule gains test paths, the patterns of the files it counts as tests besides
  the built-in ones: dacc_work::Rule and dacc_rules::Rule have a new field tests
  (dacc_rules::Rule is built with Rule::new(id, measure) and the new builder
  with_tests), and the rule! macro fills it with an empty list when the record
  has none, so a record written before stays as it was; the built-in
  classification (a tests directory in the path, tests.rs, *_tests.rs, a file
  with #![cfg(test)], items under #[cfg(test)]) stays and tests only adds to it,
  with path globs relative to the member directory in the same language as the
  scope, include globs only (a leading ! is refused, because the field only adds
  and an exclusion would have no clear meaning); the classification is per rule,
  so two rules may judge the same file differently, and everything that tells
  tests from production code for a rule uses the classification of that rule:
  the test limit of FileLines, TestLocality, the production_only filter of
  ForbiddenPattern, MarkerNear and PatternInventory, the count of files scanned
  by a rule that the gate step rules checks (rule-scope-empty), and the
  applicability of dacc.allow entries (an entry for a file that became a test
  file under production_only is an entry for a file the rule does not scan); the
  field is taken by a closed list of measures, FileLines, TestLocality, and
  ForbiddenPattern, MarkerNear and PatternInventory only when production_only is
  true, and every other measure (FileBytes, NoModRs, NoPartFiles,
  NoNumberedParts, PubModCount, RequiredAttr, the graph measures) and a pattern
  measure with production_only false refuse it with a message, in the projection
  reader, in Rule::validate and in the registry scan, because a field that
  changes nothing must be a refusal and not silence; the dacc.rules projection
  takes the optional key tests=a;b after the measure parameters, members and
  scope (a projection without it is read and written byte for byte as before,
  and an older tool refuses the key as an unknown parameter); the ratchet gains
  the knobs tests widened (a glob is added, or the field goes from absent to a
  list; one knob per added glob) and tests changed (a glob is rewritten, a
  removal together with an addition; one knob), because more test files mean
  less production code judged and so a looser rule, the compare is the one of
  the scopes (glob::scope_change) read from the other side, and removing a glob
  or emptying the field is free`: if your test files are named other than
  tests.rs and *_tests.rs or live outside a tests directory (tests_*.rs,
  test_*.rs, *_tests/), FileLines judges them by the production limit and
  production_only measures scan them; name them with tests as the last field:
  dacc_work::rule!("r-file-size", origin: crate::adr::adr_..., measure:
  dacc_rules::Measure::FileLines { limit: 500, test_limit: 1000 }, known: &[],
  tests: &["**/tests_*.rs", "**/test_*.rs", "**/*_tests/**"]) and run cargo dacc
  emit rules. Globs are relative to each member's crate directory, include only;
  the built-in ones stay. Order of the optional fields: origin, measure, known,
  inventory, members, scope, tests; Only FileLines, TestLocality and the pattern
  measures with production_only: true take the field. Adding or rewriting a glob
  needs a Dacc-Loosen trailer. Rust API: u-1-1-0-rules-api
- `the Rust API of the rules changed: the enum dacc_rules::Measure of 1.0 is
  removed and the name Measure is now a type alias of MeasureOf<Static>, the
  registry form of the generic enum MeasureOf, with new variants,
  dacc_rules::Rule and Verdict are #[non_exhaustive] and Rule::measure is a
  MeasureBuf, check_crate refuses a rule limited to members (check_member takes
  the member name), dacc_work::Rule and dacc_scan::rules::ScannedRule have new
  fields, and dacc_scan::ScanError has the variant StaleSnapshot`: only Rust
  code that uses dacc_rules, dacc_work::Rule or dacc_scan::rules needs these
  edits; records need none. (1) Measure is an alias of MeasureOf<Static>: a
  match on Measure, MeasureOf or Ty needs `_`. (2) dacc_rules::Rule and Verdict
  are #[non_exhaustive]: build a Rule with Rule::new(id, measure) and
  with_members, with_scope, with_tests; read a Verdict by field or `..`.
  Rule::measure is a MeasureBuf: replace Measure::parse(kind, params) by
  MeasureBuf::parse, turn a registry measure into one with measure.to_buf()?;
  Rule::loosened_by replaces MeasureBuf::loosened_by. (3) check_crate refuses a
  rule with members: call check_member(member, crate_dir, root_file, rules,
  allow). (4) Add members: &[], scope: &[], tests: &[], inventory: &[] to each
  dacc_work::Rule literal, Vec::new() to each dacc_scan::rules::ScannedRule
  literal. (5) A match on dacc_scan::ScanError needs `_` or StaleSnapshot
- `a new command, cargo dacc rules [--format json], judges the shape rules of
  every workspace member for a CI, without the nineteen steps of the gate (fmt,
  clippy, the tests of the product) and without a build: it runs the same
  functions as the gate steps workspace, rules projections and rules, so the two
  do not diverge (gate::rules::judge_tree; the gate step rules is now a thin
  wrapper around gate::rules::ruling, and the stale-snapshot and
  stale-projection checks are shared functions of gate::freshness), and it
  refuses with the same codes and the same reason text as the gate:
  workspace-stale and workspace-not-read (the snapshot is stale or cargo
  metadata fails), rules-stale (a projection is stale or missing),
  debt-over-capacity, packaged-marker-in-tree, rule-scope-empty (a rule whose
  scope and members match no file in any member) and step-failed with the reason
  "rules: N violations in the tree — see the list above" for violations; a stale
  projection is a refusal, never "clean"; the list of violations is complete and
  grouped by member (the violations of the workspace as a whole, such as an
  empty rule scope, under the name workspace), with no "and N more" cut that
  cargo dacc status makes; the last line is the verdict, RULES OK (N members
  checked), RULES OK (not run) when the tree has neither dacc.rules nor rule
  records (the step is named not run, as in the gate), or RULES REFUSED:
  <reason> [<code>] preceded by a fix: line when there is a fix; the exit code
  is 0 when the rules hold, 1 for a refusal and 2 for a bad usage or a tool
  whose version differs from the one the tree pins (tool-version-drift, as in
  the gate); with --format json the last line is a dacc-outcome whose data.rules
  is a dacc-rules object with the keys schema, ok, checked, skipped,
  members_checked, violations, members (per member: member, violations and all
  lines), graph_rules and note; the graph measures (BannedEdges, LintsInherited,
  Acyclic, BuildScripts) are judged when the registry compiles, not by this
  command and not by the gate step rules, which skips them as well: the output
  carries a note line saying so and graph_rules counts the rules of that kind,
  so that a CI does not take the graph for checked; the command is read-only
  (cost class registry), and its line in help --format json has the answer
  outcome; AGENTS.md gains a line naming the command`: nothing to do in a
  project that does not use the command. A CI that wants the rules without the
  whole gate calls cargo dacc rules [--format json] and reads the exit code (0
  holds, 1 refused, 2 bad usage or tool-version-drift) instead of a script
  around cargo dacc status --format json, which cuts the list after two lines
  per member and exits 0 by design; that script can go. The text is the full
  list by member with the verdict RULES OK (N members checked) or RULES REFUSED;
  with --format json read data.rules (violations, members[].lines, graph_rules).
  It runs no compile, so the graph measures (BannedEdges, LintsInherited,
  Acyclic, BuildScripts) stay with the build of the registry crate: a CI that
  must hold them keeps that build. doc/workspace.tsv and dacc.rules must be
  fresh (cargo dacc emit workspace, emit rules) or it refuses with the gate's
  codes; cargo dacc emit all refreshes AGENTS.md
- `a new command, cargo dacc run <test|clippy|check|build|doc> [cargo args]
  [--format json] (decision 73), starts cargo in one call: without a shell, as
  separate words, with --message-format=json inserted right after the verb —
  before the user's arguments and before the first -- — so cargo dacc run clippy
  --all-targets -- -D warnings reaches clippy as written; the full output of
  cargo, stdout and stderr together, is written to
  <target_directory>/dacc-run/<verb>-<unix ms>-<pid>.log, where the target
  directory is named by cargo metadata --no-deps (a project's build.target-dir
  is honoured, CARGO_TARGET_DIR of the environment is respected and never
  overridden, --manifest-path of the user goes to the metadata call too) and the
  directory keeps at most twenty logs of exactly that name form — older ones are
  deleted, foreign files are not touched, and parallel runs do not overwrite
  each other; the first line, log: <path>, is printed before cargo starts and
  flushed (on stderr with --format json, so the last line of stdout stays the
  outcome), so a run killed by a client timeout or sent to the background still
  has a named log; the answer is the digest of the failure display of a gate
  step (the same code as the digest command, with the source: line and the exact
  suppressed count), the counts of passed and ignored tests only for the test
  verb (the other verbs make no claim about tests), and for the test verb a run
  in which no test ran — --no-run, a filter that matches nothing, -- --list —
  prints no test ran instead of the counts, since an empty check is never green
  (the exit code stays cargo's; data.tests_ran says the same in JSON, for the
  test verb only), and warnings by code with counts; when cargo failed and the
  digest names no error or failed test (a manifest error, an argument cargo does
  not understand, a killed process) the last lines of the log are shown, so a
  failure never comes without a reason; cargo decides the exit code, not the
  digest: 0 on success, 1 on a failure or a death by a signal (cargo itself
  answers 101), 2 on a refusal to start, and the last line is the verdict RUN OK
  <verb>, RUN FAILED <verb> (cargo code N) or (signal), RUN REFUSED …; a verb
  outside the closed list (run, nextest, publish, an option in place of a verb)
  is refused with run-verb-refused, and before the first -- the arguments
  --config, -Z (also inside a cluster of short flags, such as -qZ),
  --message-format, --fix (it rewrites the sources of the tree, the registry
  crate among them) and --open (it starts a browser) are refused with
  run-arg-refused — arguments after -- go to the test binary or clippy as they
  are and are not checked; the further codes are run-no-cargo-tree (cargo
  metadata names no target directory, for instance an unreadable manifest, exit
  2), run-not-started (the log cannot be opened or cargo cannot be started) and
  run-failed (the machine outcome of a failed run); --format json (a flag of the
  command only before the first --, so the test binary's own --format after --
  is not taken) makes the last line a dacc-outcome whose data carries verb,
  cargo_code (null for a signal), log, digest (the same dacc-digest object as
  the digest command) and, when the digest names nothing, tail; the command
  works in any cargo tree, with no registry and no git, and writes nothing to
  the registry or the journal — a run is no proof for a landing and does not
  replace the gate; cargo dacc help lists it in the cost class gate, not marked
  as mutating, as the gate is not (it writes only the build directory);
  format::scan, the peek of the format and the failure report of the binary now
  stop at the first --, since what follows is not a flag of any command; the
  invariant i-run-closed-verbs holds the closed list and the full log by anchors
  and a test; AGENTS.md gains a line naming the command instead of cargo run
  through filters`: nothing to do in a project that does not use the runner. An
  agent that ran cargo test, clippy or check through tail and grep calls cargo
  dacc run <test|clippy|check|build|doc|nextest> [cargo args] [--format json]
  instead: cargo starts without a shell with --message-format=json, the full log
  stays in <target dir>/dacc-run/ (twenty logs), the first line log: <path> is
  printed before cargo starts, and the answer is the digest and the log path;
  the exit code is cargo's (0, 1 for a failure or a signal, 2 for a refusal).
  --config, -Z, --message-format, --fix and --open are refused before the first
  -- (run-arg-refused), another verb with run-verb-refused. A run is no proof
  for a landing and does not replace the gate. The flags of every command now
  end at the first --: a program that passed --format json after -- to a test
  binary no longer gets the outcome. See adr-2026-073
- `the gate refuses a rule whose scope pattern, exclusion or test path selects
  no file in any member, and names the pattern`: nothing to do for a project
  that has not adopted the scope of a rule (the measures ForbiddenPattern,
  MarkerNear and PatternInventory, and the fields scope, members and tests of
  1.1): the gate step rules now refuses with rule-scope-empty, naming the rule
  and the pattern, a rule in which any include pattern of the scope, any
  exclusion (!pattern) or any test path selects no file in any member, where one
  live pattern used to hide the dead ones. Correct the pattern or remove it; run
  cargo dacc rules to see them all. An include pattern counts the files the rule
  really scans, an exclusion the files of the include patterns it removes, a
  test path the files it names. Removing a dead exclusion or test path makes the
  rule stricter and is free; removing or rewriting a dead include pattern needs
  a Dacc-Loosen trailer (scope narrowed, scope changed). Rust API: see
  u-1-1-0-rules-api
- `doc/workspace.tsv names the kind of every dependency: the deps= field lists
  the dependencies on members of the same workspace as <name>:<kind>, kind is
  normal, build or dev (for example deps=dacc-core:normal,dacc-journal:dev); a
  dependency declared in several kinds is one entry per kind, entries are
  ordered by name and then normal, build, dev; external crates are not in the
  snapshot; the header of the file describes the format; the snapshot of 1.0.0
  (names without kinds, a one-line header) is stale`: only a project that keeps
  doc/workspace.tsv does this: without that file the gate steps workspace and
  rules are not run, and there is nothing to regenerate. There, run cargo dacc
  emit workspace and commit doc/workspace.tsv (cargo dacc commit regenerates it
  itself). The snapshot of 1.0.0 (names without kinds, a one-line header) is
  stale: until it is regenerated the build of the registry crate is refused with
  ScanError::StaleSnapshot, and the gate step workspace and cargo dacc status
  report it stale with this fix. In the new snapshot deps= lists the
  dependencies on members of the same workspace as <name>:<kind>, kind normal,
  build or dev (deps=dacc-core:normal,dacc-journal:dev), one entry per kind,
  ordered by name, then normal, build, dev; external crates are not in it. A
  script of the project that reads deps= splits an entry at the colon. Nothing
  else in the project changes
- `the norm "a Toil work declares a radius no higher than Local" judges a work
  that is not landed yet: a Toil work with a radius above Local that is landed,
  landed from history or abandoned no longer fails the build of the registry
  (E0080), and emit_registry generates for each work
  dacc_work::toil_radius_settled(&w::WORK, WORK_STATES) instead of
  dacc_work::toil_within_local_radius(&w::WORK); the message is the same, "dacc:
  the Toil work <ident> declares a radius above Local"`: nothing to change: do
  not lower the radius of landed Toil works (the earlier advice to lower the
  radius of landed works no longer applies); their records stay as landed and
  cargo dacc metrics keeps counting their radius. A new Toil work above Local is
  refused as before: a planned or started one fails the build, so the commit
  hook and work done refuse it (work done builds the tree of the future commit,
  where the landing events of the work are not written yet). A build.rs
  assembled from separate scan functions keeps
  dacc_scan::plan::emit_toil_checks, which judges every Toil work in any state;
  emit_unsettled_toil_checks needs the WORK_STATES that emit_registry generates
- `a newer tool works with a tree that pins an older dacc-work of the same
  major, from 1.1, and leaves the generated files to the pinned version: commit
  and work done do not regenerate AGENTS.md, the workspace snapshot, the rule
  projections and the upgrade-notes blocks (regen_command still runs), the gate
  steps directives, workspace, rules projections and changelog are not run,
  status does not call the files stale, and emit refuses with the new code
  generated-by-pin; tool-version-drift stays for a tree newer than the tool, of
  another major or pinned below 1.1, and commit, work done and every kind of
  emit (--check too) now check the version before they regenerate or write
  anything`: nothing to do: a release no longer forces a commit on a project.
  Raise the pin (the dacc version of the registry, then cargo update) when the
  project wants the new release, and run cargo dacc emit all then. Until that,
  the files the pinned release generated are read by the pinned build and not
  rewritten by the tool, and a newer tool says so in one line: status shows
  generated:, commit and work done print not regenerated:, the gate names its
  four freshness steps as not run. A script that runs emit all against an older
  pin gets generated-by-pin, and emit all --check exits 0 without judging. A pin
  below 1.1 is refused as before: raise it to 1.1 or newer.
- `an upgrade! record says whether the project must act: the optional field
  action (UpgradeAction::Required, UpgradeAction::None, or Unmarked for a record
  of the old form) is written in the section after a semicolon, and cargo dacc
  upgrade shows the required records first with their how text and the others
  one line each, within the ceiling of the reading commands; the how text of a
  record of DACC itself is at most 900 bytes`: nothing to change in your
  records: a record without the section builds as before and reads as Unmarked,
  shown as required. To say that a record of yours needs no action add a section
  after the semicolon: how: ...; action: UpgradeAction::None (use
  dacc_work::UpgradeAction or dacc::UpgradeAction; Required is the other value).
  cargo dacc upgrade --registry [<from>] <to> [--full] [--format json] reads
  your own doc/upgrade records (without the flag: the steps of DACC, shipped
  with the tool) and prints the required first with their how (all of them or
  none, within 8 KB: then one line each and the way to the how, cargo dacc show
  <id> or --full), then the others one line each with the cut named (shown X of
  Y); in JSON every record has action and how_shown says whether the how is
  there; cargo dacc ls upgrade --status required lists them. The enum is
  #[non_exhaustive]; see adr-2026-076
- `the Upgrade notes of CHANGELOG.md are generated from the upgrade! records:
  cargo dacc emit changelog [--check] writes the lines between the markers <!--
  dacc:upgrade-notes <version> --> and <!-- /dacc:upgrade-notes --> (each alone
  at the start of a line), one item per record whose to is that version, in the
  order of the file names of the records, wrapped greedily at 80 characters with
  a two-space continuation indent; cargo dacc commit and work done regenerate
  the file and include it, the gate gains the step changelog (19 steps, and help
  --format json lists them in a new order), cargo dacc status lists a stale
  file, and the codes changelog-stale and changelog-block are new`: nothing to
  do for a release you have not marked: a project without a CHANGELOG.md or
  without any marker is not judged, and releases older than the oldest marked
  block are hand-written history that is never judged. To have the notes of a
  release generated put the line `<!-- dacc:upgrade-notes 1.2.0 -->` (the
  version is the to of the records) under the paragraph that introduces the list
  and the line `<!-- /dacc:upgrade-notes -->` after it, run cargo dacc emit
  changelog [--check] and commit CHANGELOG.md; only the lines between the
  markers are rewritten. A release newer than the oldest marked block must have
  its block before its records are committed (changelog-block); a stale block is
  refused as changelog-stale; commit and work done regenerate it. Removing a
  marked block needs a Dacc-Loosen trailer. The gate gains the step changelog
  after rules: read gate_steps of help --format json by name
- `the rules now see the other cargo targets of a member: besides the directory
  of the crate root file (src/, or the whole crate directory for a root such as
  lib.rs) and tests/, dacc_rules::check_crate and check_member, the macro
  check_crate!() and the gate step rules walk the directories benches/ and
  examples/ under the crate directory (the whole tree below each, walked as src/
  is: a target/ directory and a nested package with its own Cargo.toml are
  skipped, a symlinked directory is an error) and the file build.rs in the crate
  directory; before, a file there was seen by no rule, so a pattern forbidden by
  a ForbiddenPattern rule, an over-long file, a mod.rs or a numbered part passed
  in benches/zz.rs, examples/x.rs or build.rs (the old scripts caught them, the
  rules did not); the paths stay relative to the crate directory (benches/x.rs,
  build.rs), so a scope such as benches/** selects the files and a scope such as
  src/** still does not, which is how a rule keeps out of them; the
  classification of tests is not changed: the built-in one knows only a tests
  directory in the path, tests.rs and *_tests.rs, so benches/, examples/ and
  build.rs are production files for every rule (the production limit of
  FileLines, TestLocality flags an inline test module there, ForbiddenPattern,
  MarkerNear and PatternInventory with production_only=true scan them) until a
  rule says otherwise with its tests field (tests: &["benches/**"]); every
  consequence follows from the file being one of the scanned ones:
  dacc_rules::Verdict::files counts them, Verdict::scope_files counts the ones a
  rule with a scope or members selects (so the gate step rules no longer refuses
  with rule-scope-empty a rule whose scope names only benches/**, examples/** or
  build.rs when such a file exists in some member), an entry of dacc.allow for
  such a file is judged by the same two-way ratchet as any other (before, it was
  an entry for a file that is not among the scanned sources), a file there that
  does not parse is an error as in src/, and the message of a crate with no .rs
  file at all now names benches/, examples/ and build.rs too; the paths are the
  ones of the default layout: a path that Cargo.toml overrides ([[bench]] path,
  [[example]] path, build = "...") is not followed; the macro does not track
  these files as dependencies of the build (the library does not compile them),
  so an edit only there is found by the gate, which walks the same files; the
  dacc.rules projection, the dacc.allow format and the Rust API (the signatures
  of check_crate and check_member, Rule, Measure) are unchanged`: only a project
  with rules is affected: run cargo dacc gate (or cargo dacc rules) after the
  tool is updated. The rules now also see the directories benches/ and examples/
  under the crate directory and the file build.rs, so a rule that passed on 1.0
  can list violations there, as member: benches/x.rs: r-rule: ..., and the build
  of a member that calls check_crate!() fails with the same lines. For each
  choose: (1) fix it; (2) record known debt: dacc_work::Known { path:
  "crates/x/benches/b.rs", measure: 612, discharge:
  dacc_work::DebtDischarge::ByWork(crate::work::w_split_b) } in the known list
  of the rule, then cargo dacc emit rules (a new dacc.allow line needs a
  Dacc-Loosen trailer and counts against debt_capacity); (3) narrow the scope of
  the rule, scope: &["src/**", "tests/**"], or declare these files tests with
  tests: &["benches/**"] (Dacc-Loosen trailer)
<!-- /dacc:upgrade-notes -->

### Fixed

- A grant of rights landed by the ritual of decision 79 is in force
  (`unlanded-grant`). The ritual puts the grant into an earlier commit of the
  work and lands the work with `work done` without paths, in a commit that
  carries only the journal (`commit = "self"`); the next work then was refused
  with `unlanded-grant` for good. A grant, and a move of
  `admission_approved_through`, is now in force when a landing of the journal
  covers its commit: the event names the commit, the landing `self` was made by
  the commit itself, or the commit has the `Dacc-Work` trailer of the landed work
  and is reachable from the parent of the landing, whether the work was landed
  with or without paths (`work land` names one commit and covers the earlier
  commits of its work the same way). A landing covers the earlier commits of its
  work only if it can have judged them: it has the gate evidence, it is not the
  initial landing, and its executor held `loosen` in the rights of the landing,
  read at its parent as described below (a landing of 1.0 did not judge those
  commits). Any other
  landing, a landing restored from history and one with no executor cover only
  the commit they name.
- A move of `admission_approved_through` right after a commit whose `dacc.toml` the
  tool cannot read (a key renamed since) is a grant like any other. Before, an
  unreadable parent gave no knob, so two commits, one that breaks the file and one
  that repairs it and moves the boundary, led the boundary past the landing and
  approved every grant before it. An unreadable parent now counts as "no key",
  and an unreadable new side gives no knob: the next readable commit is judged
  against it. The boundary of the review binding reads the sides the same way.
  Such a commit can be landed: the rights at its parent read an unreadable
  `dacc.toml` as "no boundary" (which approves nothing), and the loosening judge
  (landing, the commit-msg hook, `msg-check --range`) counts an unreadable parent
  as one loosening knob (`settings at the parent are not read`) instead of
  refusing `tree-not-read`. It needs `Dacc-Loosen` and a profile holding `loosen`,
  like a `doctest_floor` lowered behind it. A history that already holds such a
  commit is cleared by `cargo dacc work land <w-slug> --commit <move>` under a
  profile holding `loosen`; the `unlanded-grant` advice names it.
- The ritual of decision 79 lands a work whose own commits grant rights or move
  `admission_approved_through`. The rights of a landing used to be read at the
  parent of the landing, where the work's own grant is still unlanded, so a
  holder of `loosen` was refused `unlanded-grant` for the commit that the same
  landing judges. The rights and the boundary of a landing are read as if the
  commits of the work were not in the history: whatever a commit of the work
  introduced does not count for this landing, and whatever other works did stays.
  The rights are the records at the parent of the landing, where the grants of the
  work's own commits are skipped as unlanded, minus every (profile, right) that any
  commit of the work grants, on any branch and in any order. So a profile without
  `loosen` that grants itself `loosen`, or grants it again after a holder took it
  away, cannot land the work, and the grant stays out of force; a right revoked by
  anyone stays revoked, also when the revocation arrives by a merge (a merge
  resolved toward a side forked before the revocation brings the right back, and
  that is a grant of the merge, see the merge item below); a right granted by
  another landed work after the work began counts,
  except a pair (profile, right) that the work itself granted: it stays out for
  this landing even when another landed work revoked it and granted it again after
  the grant of the work, which is stricter than a world without the work. The
  refusal says so: the pair is not counted because the work itself granted it, and
  a later grant of the same pair by another work does not restore it for this
  landing; the way out is a profile holding `loosen` landing the work, whatever
  right is withheld (only it lands a work whose commit grants a right), or the
  work dropping its own grant of that pair (the commit that grants it leaves the
  history of the work).
  The boundary is the
  value at the parent of the landing when no commit of the work moved it. When the
  work moved it, a commit is approved only if it is an ancestor of that value and
  of the value at the parent of each commit of the work that moved it: the move of
  the work approves nothing for its own landing, a move back by anyone stays, and
  a boundary that another work moved forward after the move of the work (on
  another branch) approves for this landing only what was approved before the
  move of the work, which is stricter than a world without the work (a boundary
  that is missing or does not resolve approves nothing). The refusal names the
  move of the work and the value of the boundary at the parent of the landing and
  before each move; the way out is a holder landing the work, or the grant landed
  by its own work. An unlanded grant of another work in the same range still
  refuses.
- A merge commit is judged for every loosening knob, against the automatic merge
  of its parents. Before, only grants of rights and moves of the boundary were
  judged, and a merge that equalled one of its parents brought nothing: a line of
  `dacc.allow` added while resolving a merge was accepted by `msg-check --range`,
  landed by `work land --commit <merge>` under a profile without `loosen` and
  passed by the journal recheck, and an ordinary commit with the same line was
  refused; a right revoked, or the boundary (`admission_approved_through`,
  `review_binding_through`) tightened, on one side came back by a merge resolved
  toward the side forked before it (`-X ours`, `-X theirs`, a record taken from
  the other branch, an octopus), and nothing judged what came back. The reference
  of a merge is its automatic merge, `git merge-tree --write-tree` of its
  parents (git 2.38 or later; an octopus folds the parents one by one), and the
  knobs of a merge are what its tree loosens against the reference, computed by
  the same functions as for an ordinary commit: a line of `dacc.allow`, a rule
  of `dacc.rules` or its scope, `check_crate!(`, a component exempted,
  `doctest_floor`, `debt_capacity`, `derived_paths`, a right granted, either
  boundary moved forward, an intake, a level, a changelog block, a parent
  setting the tool cannot read. A merge with no edit made while resolving it has
  the reference as its tree and brings no knob, and what each side brought with
  its own commits is judged in those commits and not again; a value the merge
  took from one parent, which the other side had tightened, is a knob. A file the
  sides edited so close that git cannot merge it (a conflict) has no automatic
  result: it is compared with each parent in turn and the knobs are the union,
  that is, wider than the narrower side. This is closed on the safe side, and a
  merge that only united lines of a conflicting `dacc.allow` or a conflicting
  admission record needs a `Dacc-Loosen` reason and a landing by a holder of
  `loosen` like any other (a merge of the same edits in separate places of the
  file is clean and free). If `git merge-tree --write-tree` is not available
  (git older than 2.38) or gives no result (parents without a common base), the
  whole merge is compared with each parent, the knobs are the union over the
  parents, and the refusal says that the automatic merge was not available; the
  value of one side is never taken as nothing.
  The same judgement is made everywhere a commit is judged: the `commit-msg`
  hook (the index of a merge being made is compared with the automatic merge of
  `HEAD` and `MERGE_HEAD`, so a clean merge needs no trailer for what its sides
  carried, and an edit made while resolving it needs one), `msg-check --range`,
  the landing (`work land --commit <merge>`, the merges of a work that the
  landing of the work judges and covers by the trailer), the approval of grants
  (`unlanded-grant`), the rights and the boundary read for a landing, and the
  journal recheck of `review_binding_through` (a merge that brings back the
  earlier value is a move forward and keeps the boundary out of force until a
  holder lands it). What a merge is judged for is what is covered: the grants
  and the boundary of a merge are the same knobs that its landing judges, and
  the journal recheck of `review_binding_through` counts the merges of a work
  among the commits that the landing of the work covers, as the approval of
  grants does: a holder who lands a work by `work done` without paths lands its
  merge that brought the boundary back, and the boundary holds (before, the
  recheck looked among the commits without merges, kept naming the merge after
  the landing, and `work land <w-slug> --commit <merge>` was refused because the
  work was landed).
  A merge that carries the `Dacc-Work` trailer of a work and lies before its
  landing is a commit of that work: the landing judges it with the same knobs
  (the `loosen` right is needed for its edit) and covers it, so a holder lands
  such a merge with the work, `work done` without paths included, and a profile
  without `loosen` that grants itself a right in the merge is refused naming it. Any
  other merge with a knob is landed by `work land <w-slug> --commit <merge>`
  under a profile that holds `loosen`; when the work of the merge is already
  landed, the refusal says so and names no landing, because none can reach it.
  `msg-check --range` asks a merge with a knob for a `Dacc-Loosen` trailer. A
  history that holds a merge which resolved a conflict toward a wider value, or
  brought back a right or a boundary that a side had taken away, meets
  `unlanded-grant` or `loosening-unstated` at that merge until its work was
  landed after it by a holder.
  Merge attributes and drivers do not decide the reference. `git merge-tree`
  reads the `merge` attribute from the checkout, `.git/info/attributes` and
  `core.attributesFile`, and the default driver from `merge.default`, and read
  as it was a merge resolved by `merge=union`, or by `merge=ours` with a driver
  of the configuration, was the reference itself and brought no knob: a right
  that main had revoked, or a line of `dacc.allow` that main had removed, came
  back unjudged (`msg-check` passed, and the profile landed a loosening), and the
  verdict on an old merge changed with the checkout of `HEAD`. The reference is
  read without them: `GIT_ATTR_SOURCE` is the empty tree (git 2.41 or later;
  older git ignores the variable and reads the checkout), `core.attributesFile`
  is the null device and `merge.default` is empty (`text` would let a
  configured `merge.text.driver` take the place of the built-in merge). A
  configured driver that no attribute names is not run, with one exception: the
  empty `merge.default` names the driver with an empty name, and a `merge..driver`
  key in the configuration (a `[merge ""]` section, or `GIT_CONFIG_KEY_<n>` in the
  environment) would settle a file with no attribute at all. `git config --get
  merge..driver` finds it, and the merge is then compared with each parent; the
  other configured drivers, such as `merge.text.driver` or the journal driver of
  the project, change nothing. `.git/info/attributes` and the system
  attributes file have no switch: before the reference is trusted for a path of
  a knob, `git check-attr merge` under the same pins names the paths with a
  `merge` attribute, and such a file is compared with each parent like a
  conflicting file; so is the whole merge when `git check-attr` gives no
  answer. This is closed on the safe side: a merge that united the
  lines of both sides by `merge=union` needs a `Dacc-Loosen` reason and a landing
  by a holder of `loosen`. With git 2.41 or later the verdict on a merge does not
  depend on the `.gitattributes` of `HEAD`; older git ignores `GIT_ATTR_SOURCE`,
  and there the checkout can still change the verdict, but only toward the
  stricter side (a path whose attribute lies in the checkout is compared with each
  parent).
  The automatic merge is computed only for a merge that touches a path of a
  knob (the settings, the rules, a debt list, the records of admission,
  components, intakes and levels, the workspace snapshot, the changelog, a root
  file of a member), and once per run.
- The right in force and the knob of a grant read the `rights` field of an
  admission record with one parser. Before, the knob ignored whitespace and the
  right in force wanted the exact text `loosen: true`: a record written
  `loosen:true` was a grant that a holder landed and still gave no right, and a
  commit that only added a space brought the right into force with no knob for
  any landing to judge. Spacing around the colon is now not significant for
  either, and a field part counts as a right only when it is `<right>: true` as
  a whole; a leading `r#` of a field name is dropped, so `r#loosen: true`, which
  the compiler reads as the field `loosen`, is the same right (before, it held the
  right for the compiled registry and lost it for the tool). No action is needed;
  a record whose `loosen:true` or `r#loosen: true` a holder landed now holds the
  right.
- A grant knob carries its profile and right as fields, produced where the knob
  is computed; the ritual no longer reads them back out of the knob text. The
  text was split at the first `: `, so a record `doc/admission/a-boris: x.rs` was
  read as the profile `a-boris` with the right `x: landing`, the pair that the
  landing subtracts was wrong, and a work that created such a record landed
  itself under that profile (the event then named an executor the journal does
  not fold), and `a-boris`, whose name is a prefix of it, was refused for the
  record. In a project with a registry the build already refuses such a file
  name (the slug check of `dacc-scan` accepts only `a-z`, digits and a hyphen),
  so this is a defence in depth: only a tree that is not built, such as a
  journal-only recheck, reaches the case. No action is needed.
- A limitation record whose state the journal contradicts no longer builds, and
  the refusal names the record and the next step. Before, a `Live` limitation
  stayed open on paper after its declaring works had landed (70 records of the
  registry of DACC itself), and `Resolved(w)` was never checked. The scan now
  generates one check per limitation, evaluated by the compiler. A declaring
  work is a Divergence work that names the record, what `cargo dacc refs` lists;
  a Defect is never one. Refusals, each with its own message: the limitation is
  `Live`, a declaring work has landed and none is planned or started (dropped
  works count neither way): mark it `Resolved`; the limitation is `Resolved(w)`
  and `w` has not landed (landed from history counts; a work that landed before
  the journal began has no events and counts as planned, so its stale `Live`
  record builds silently, and the message for `Resolved` names the route,
  `cargo dacc journal import --work <basis> --land <w>`); `w` was abandoned:
  name the work that landed, or restore `Live`; `w` is neither a Divergence
  work naming this limitation nor a Defect work; or a declaring work is planned
  or started while the record is `Resolved`: the message names that work, and
  the record stays `Live` until it lands or is dropped (the interim form of
  this release built such a record, so this is narrower). A boundary the build
  does not close: a Defect work has no field that names the limitation, so a
  landed Defect about another promise can be named by `Resolved`, and nobody
  checks that its test was sufficient. A `Live` limitation with no declaring
  work still gets the old, aggregate message, one with only dropped works
  builds, and an `Accepted` one is judged as before. Only `emit_registry`
  generates the check, so a `build.rs` built from the separate `emit_*`
  functions, which may not generate `WORK_STATES`, keeps building. New public
  API: the const function `dacc_work::limitation_lifecycle`, the enum
  `LimitationLifecycle` (both re-exported by `dacc`) and
  `dacc_scan::plan::emit_limitation_lifecycle_checks`: a `build.rs` that uses
  the separate functions and also scans the journal with
  `dacc_scan::journal::scan_journal`, which generates `WORK_STATES`, can call it
  directly (the generated text names a hidden helper of `dacc-work`, so keep the
  two crates on one version); `limitations_declared` and
  `emit_limitation_checks` are unchanged. A registry that kept its `Live`
  limitations after their works landed must mark them `Resolved`
  (u-1-1-0-limitation-status).
- The journal step of the gate no longer hangs without a verdict when there are
  many event files. `proof::run_with_input` wrote the whole list of paths into
  the stdin of `git hash-object --stdin-paths` before it read the stdout; with
  4000 event files the answer of git is about 164 KB, and where the pipe buffer
  is smaller than the answer (8 KB for a user whose `pipe-user-pages-soft` is
  used up) git and the gate waited for each other. The write now runs in its
  own thread, and a refusal of the OS to give a thread is a refusal of the
  step, not a panic. The test
  `journal_gate::many_event_files_do_not_hang_the_journal_step` holds it.
- The guard of external names (decisions 9 and 81) reads the list of boundary
  files from the tree or the commit it judges. The gate step `external names`
  and the pre-push hook read `doc/names-boundary.txt`: a path on a line, `#`
  starts a comment; the files of the list are not searched whole, the comment
  lines of the list itself are judged, a path matches whole, not as a mask or
  a prefix, and with no list there are no exceptions.
- The pre-push hook judges the content of files with the same code as the gate
  step (Rust, case folding without a locale). Before, `git grep -i` let the
  capital forms of non-ASCII names through under `LC_ALL=C`, and `git grep -I`
  took a file with the attribute `-diff` (in `.gitattributes` or
  `.git/info/attributes`) for a binary one and skipped it. Now `-diff` hides
  nothing; a file is binary, as in the gate step, if it has a zero byte in its
  first 8000.
- For a new branch and for a remote tip the hook does not know, pre-push judges
  only the commits that no ref `refs/remotes/<remote>/*` holds; before, it
  judged the whole history. With no refs of the remote, it still judges all of
  it.

## 1.0.0 — 2026-10-18

There is no 0.7.0 release: everything prepared for it ships in 1.0.0, so the
upgrade from 0.6.0 is a single step.

### Upgrade notes

Generated by `cargo dacc upgrade 0.6.0 1.0.0` from the `upgrade!` registry:

<!-- dacc:upgrade-notes 1.0.0 -->
- `a grant of rights in an admission! record counts only when a profile holding
  loosen has landed it; a project with admission records older than this rule
  sets the boundary of approved history by one bootstrap landing`: a project
  that has never set admission_approved_through lands ONE bootstrap work that
  sets it, and only it can: (1) set admission_approved_through in dacc.toml to
  the commit the upgrade starts from (a hexadecimal commit hash, git rev-parse
  HEAD): grants in that commit and its ancestors count as approved without
  landing; (2) in the same commit give the maintainer profile the loosen right
  in its admission! record (loosen: true; a 0.5.2 project with no admission
  records adds the records, the maintainer with authorship, landing,
  irreversible and loosen true); (3) land that commit with the maintainer
  profile: DACC_EXECUTOR=<maintainer> cargo dacc work done <w-slug> -m
  "<TYPE>(scope): initial approval of admission rights" --trailer "Dacc-Loosen:
  initial approval of rights at the upgrade" -- dacc.toml
  doc/admission/<maintainer>.rs (or commit it with the same trailer and run
  cargo dacc work land <w-slug>); the landing reads the rights from the tree of
  that commit itself and skips the unlanded-grant check, the gate and landed
  events carry bootstrap = "true", and the loosen grant of that commit counts as
  landed by it; the executor must hold landing and loosen in that tree, and the
  boundary must name a commit of the history of its parent; the candidate tree
  is the parent commit plus those two paths, so commit the rest of the move
  first with loosen: false in the record (a record without the field does not
  compile), and land the works of the move with work done after the bootstrap: a
  work whose own commits precede it cannot be landed later by work land of those
  commits, because the rights are read from the parent of the landed commit;
  this is possible only if no commit in the history has ever had the key in
  dacc.toml: once the key exists anywhere in history no bootstrap is possible
  again, removing the key or narrowing loosen later does not reopen it, and the
  gate refuses a bootstrap mark without these grounds as bootstrap-unjustified;
  from then on the usual rules hold: a boundary moved forward is a loosening
  landed by a profile holding loosen, a boundary that names no commit is refused
  as approved-through-unresolved, and a grant after the boundary that no holder
  of the right landed is refused as unlanded-grant
- `AGENTS.md is generated by cargo dacc emit all from the settings of dacc.toml
  and the commands of the tool, and the gate step directives refuses a stale
  file; the commands, the rituals and the settings of the methodology are no
  longer written by hand into instruction files`: run cargo dacc emit all and
  commit AGENTS.md; delete the hand-made copy of the command table and of the
  ritual (for example a rules file such as ops-dacc.mdc and the mirrors that
  import it) and let the instruction files of your agents point at AGENTS.md;
  what is specific to the project (red lines, coding rules, language) stays in
  the files of the project, emit all writes only AGENTS.md and does not write
  CLAUDE.md, QWEN.md or AGENT.md, so a tool that reads only its own file keeps a
  one-line file that imports or names AGENTS.md; the gate step directives (cargo
  dacc emit all --check) refuses a stale file
- `dacc_core::BreakingRef and dacc_core::GateRef are removed (the scan never
  generated them); dacc_scan::ScanError is #[non_exhaustive] and its Parse
  variant now carries `position: Option<Position>` and the record path instead
  of the bare module stem`: replace BreakingRef and GateRef with the reference
  of the record kind you mean (AdrRef, SupersededRef, ...); add a wildcard arm
  to every match on ScanError and read ScanError::Parse { file, position, detail
  } with the new field (or `..`); ScanError now implements std::error::Error, so
  `?` into Box<dyn Error> works
- `a doctest_floor set explicitly in dacc.toml is an exact count of passed
  attacks, not a lower bound`: if dacc.toml sets doctest_floor, run the gate and
  set the key to the number of passed attacks it reports (the count must be the
  same on the development toolchain and on the minimum supported Rust version);
  a count above the floor is now refused with a message naming the number to
  write; a project that does not set doctest_floor keeps the default lower bound
  of 20
- `dacc_scan::declare_baseline! and the dacc_scan::baseline module (Entry,
  Violation, ratchet) are removed; the known debt of a tree-shape rule is a
  rule! record checked by dacc-rules`: replace a test that freezes a violation
  list with dacc_scan::declare_baseline! and compares it with
  dacc_scan::baseline::ratchet by a rule! record in the doc/rule directory: name
  the measure (for example Measure::FileLines { limit, test_limit }) and list
  every file over it in known with its measure and the discharging work, run
  cargo dacc emit rules, and put dacc_rules_macro::check_crate!(); in the crate
  root; dacc-rules applies the same strict ratchet (growth, silent shrink and a
  paid entry are all errors) and the gate step rules judges the whole tree; the
  measure of a rule! is lines, not bytes (FileLines { limit, test_limit } counts
  production lines of every .rs file of a member, tests apart), the limit is one
  number for every member that calls check_crate!(), and it cannot be set for
  one directory only: a ratchet over the size in bytes of the registry documents
  of one crate has no exact equivalent, choose a line limit and list the files
  over it in known, or give the ratchet up by a decision; the byte baseline also
  breaks by itself when introduces_norm lines are added, because the documents
  grow
- `the claim a worktree takes on a work (the ref refs/dacc/claims/<work>) gains
  a second line, claimed_at=<journal time>, the time of the started event;
  metrics reads it for the claims in flight; a claim written by the new
  cargo-dacc looks abandoned to the old one`: upgrade the cargo-dacc of every
  worktree of the repository together: a claim written by the new tool looks
  abandoned to the old one, which reads both lines as the owner path, matches no
  live worktree and lets its own work next take the work over; claims written
  before the upgrade (one line, worktree=<root>) are read as before and show
  claim time unknown in metrics; no migration of existing claims is needed, and
  a claim is released when its work lands or is dropped; if worktrees on
  different tool versions were mixed, run cargo dacc status in each and check
  that no work is held twice
- `dacc_work::WorkOrigin has a new variant Defect { specification, violated }: a
  defect fix named by the broken promise itself, without a separate limitation!
  record; work land requires --red-before for it exactly as for Divergence`: add
  a wildcard or a Defect arm to every exhaustive match on dacc_work::WorkOrigin
  (WorkOrigin is deliberately not #[non_exhaustive]); to fix a defect, create
  the work with cargo dacc work new <w-slug> --origin defect --rfc <rfc-slug>
  --violated "<the broken promise>" instead of declaring a limitation! record
  first; keep Divergence and limitation! for known limitations you want to list,
  not as the price of every fix; the work lands only with --red-before <test>
  (the test must fail on the parent commit), and an empty violated text does not
  compile
- `the scan of the registry is one call, dacc_scan::emit_registry(registry_dir,
  src_dirs, out_dir), followed by dacc_scan::anchors::emit_markup(registry_dir,
  src_dirs, out_dir); a build.rs that assembles the scan from scan_plan,
  emit_plan and scan_journal itself no longer compiles the registry: the
  generated journal.rs checks ALL_OBLIGATIONS and the other generated modules
  are written by emit_registry only, and the modules workspace, component and
  debt of dacc_scan are private, so the snapshot and the components can only be
  generated by emit_registry`: replace the body of doc/build.rs by
  emit_registry(&manifest, &[crates, xtask, manifest], &out) and emit_markup
  with the same directories, reporting an error as println!("cargo::error=dacc:
  {error}") and exit(1); in doc/lib.rs include the generated files adr.rs,
  anchors.rs, governed.rs, rfc.rs, derived.rs, plan.rs, journal.rs, commit.rs,
  debt.rs and workspace.rs from OUT_DIR (anchor.rs is now anchors.rs; the module
  path crate::anchor is unchanged); a missing registry directory other than adr
  is an empty kind since 1.1.0, so no placeholder file is needed; the scan now
  enforces what a hand-made build.rs could skip, so expect these build errors:
  the ordinal numbers of a series of decisions or specifications are contiguous
  (a gap such as 0048 then 050 is refused, fill it with a deprecated record), a
  Toil work that is not landed yet declares a radius no higher than Local (since
  1.1.0 landed works are not judged: leave their radius as it is), a #[path]
  attribute in a registry module is refused (a local record type with #[path]
  modules must become an intake! or knowledge record), one item carries at most
  one #[doc_anchor] (an anchor on a function of the old build.rs needs its own
  function); the generated files pass clippy::indexing_slicing and
  arithmetic_side_effects, so a registry crate with a strict profile needs no
  allow
- `a commit whose Dacc-Work trailers all name Inquiry works may change only the
  registry dir and Markdown`: an investigation adds no code: a commit whose
  Dacc-Work trailers all name Inquiry works and that changes any path outside
  the registry dir (doc in dacc.toml) or *.md files is refused with
  inquiry-lands-code, by the commit-msg hook and by msg-check --range; move the
  code change into a commit that names a non-Inquiry work. A range judges only
  commits whose Cargo.lock pins dacc-work 1.0.0 or newer, so earlier history is
  not judged retroactively; a tree without Cargo.lock or a dacc-work entry is
  judged, and a commit being created is always judged by the current tool
- `dacc_work::WorkOrigin has a new variant Request(IntakeRef): a work grown from
  an incoming request recorded with intake!; dacc_work gains the intake! record
  (kind, source, owner, opened, due, outcome, optional text), dacc_core gains
  IntakeRef, the scan reads doc/intake and generates the intake module and
  ALL_INTAKES, and dacc_core::date gains the const-comparable CalendarDate used
  for the intake dates`: add a wildcard or a Request arm to every exhaustive
  match on dacc_work::WorkOrigin; to track incoming requests, questions,
  observations and proposals, add intake! records under doc/intake (file
  i-<slug>.rs; owner is an admission profile; a Proposal needs text:
  include_str!(...); the due date is not before the opened date) and create the
  work from one with cargo dacc work new <w-slug> --origin request --intake
  <i-slug> instead of the Toil default; the intake outcome must be Open or
  BecameWork of that work while the work has the Request origin, and an intake
  with outcome BecameWork(w) requires w to have the Request origin on it,
  otherwise the registry does not compile; a Request work lands with an ordinary
  proof; migrating a hand-kept table: one file per row, doc/intake/i-<slug>.rs:
  dacc_work::intake!("i-w-001", title: NonEmptyStr::new("..."), kind:
  IntakeKind::Observation, source: NonEmptyStr::new("where it came from"),
  owner: crate::admission::a_maintainer, opened: dacc_core::date!(2026, 9, 10),
  due: dacc_core::date!(2026, 12, 31), outcome: IntakeOutcome::Open, text:
  include_str!("i-w-001.md")), with `use dacc_work::{IntakeKind,
  IntakeOutcome};`; the owner is the admission profile record, the due date is
  mandatory even for an observation that promises nothing, and since 1.0.0 the
  gate step intake refuses an Open intake past its due date (intake-expired), so
  choose dates you mean; closed items map to
  IntakeOutcome::DecidedBy(crate::adr::adr_...) or IntakeOutcome::Rejected {
  reason }, there is no outcome for answered by an invariant or resolved
  otherwise, and Question/Observation text is optional; a hand-written registry
  type for proposals (a local proposal! macro with #[path] modules) must go:
  #[path] in the registry crate is refused; cargo dacc ls and show do not list
  intakes yet, read doc/intake with ripgrep
- `with --format json the last stdout line of commit, msg-check, gate, work,
  slice, journal, emit, hooks, hook, metrics and upgrade is one dacc-outcome
  object; four JSON answers changed shape`: read the LAST stdout line as
  {schema: dacc-outcome, command, ok, verdict: OK|REFUSED|FAIL, code, reason,
  fix, next, changed, data}. Changed shape: commit {ok, sha} and its refusal
  {ok, code, reason, exit_code} are now the outcome, the sha is data.sha and the
  paths are changed; msg-check {ok, checked, refused} is the outcome with
  data.checked and data.refused, the code and reason are those of the first
  problem; work next printed {schema: dacc-next, ...}, now data.admitted holds
  that same object; work state printed {works, closed_slices}, now data.state
  holds it. Added lines: after a refusal of work, slice and emit the old
  dacc-error line is still printed and the dacc-outcome line follows it; gate
  keeps its {ok, ...} line and the outcome follows it. Access commands (map,
  where, ls, show, refs, find, brief, state, status, board, drift, conformance,
  survey, help) keep their own answers; their dacc-error refusals gain the
  fields fix and next. help --format json lists every command and adds purpose
  and answer to each entry, and its cost field is now a class: instant,
  registry, commit or gate
- `work land and work done require an independent review by radius: for a work
  whose radius is above local the tree before the landing commit must hold a
  review! of the work whose Reviewer::Profile satisfies the kind of independence
  of the radius against the author and the landing executor, and no review of
  the work may hold an open finding; the started event gains an optional field
  executor (the author of the work, written by work next and by the landing of
  an unstarted work), the fold exposes it (Journal::started_by);
  dacc_journal::Kind::Started is no longer a unit variant but Kind::Started {
  executor: Option<String> }; the refusal codes review-missing,
  review-not-independent and review-open-findings are new; the level requirement
  l4-review-independence is checked instead of refusing`: radius → kind: crate
  needs a different identity (another human, or another agent name/model pair),
  contract a different model, persistent a different vendor (the first segment
  of the model name), irreversible two different humans (reviewer and landing
  executor); local needs no review; a Reviewer::Outside never counts; before a
  work above local lands, record doc/review/<v-slug>.rs with work:
  crate::work::<w_slug> and reviewer:
  Reviewer::Profile(crate::admission::<a_slug>) in a commit before the landing
  one (a review added in the landing commit itself does not count), and resolve
  its findings (FindingState::Resolved); a work started by an earlier tool has a
  started event without executor, its author is unknown and the comparison with
  the author is refused — plan the work again or land it from a later work; in
  code that builds or matches journal events replace Kind::Started by
  Kind::Started { executor: None } (or a profile) in constructors and by
  Kind::Started { .. } in patterns; the gate accepts a started event without
  executor and requires a named one to have an admission record in the tree
  before the commit (journal-executor-unknown); to declare L4 a project needs at
  least two admission profiles with distinct identities and one review! linking
  a work with a recorded profile as reviewer
- `the journal names who landed a work: the gate and landed events gain an
  optional field executor (the profile whose landing right was checked); work
  land and work done always write it, the fold exposes it (Journal::landed_by),
  metrics counts landings per executor and work state shows who landed;
  dacc_journal::Kind::Gate and Kind::Landed have a new field executor:
  Option<String>`: old events need no migration: the field is optional when
  read, and an event without it folds and gates exactly as before; add executor:
  None (or a profile) to every struct literal of Kind::Gate and Kind::Landed in
  code that builds events, and `..` or an executor binding to exhaustive
  patterns on them; declare the executor of the landing with git config
  dacc.executor <profile> (DACC_EXECUTOR overrides it) naming a
  doc/admission/<profile>.rs record that holds the landing right, which work
  land and work done already required; the gate refuses a new journal.toml event
  of kind gate or landed that names no executor (a landing restored from history
  excepted) or names one with no admission record in the tree before the commit,
  with the code journal-executor-unknown
- `the Rights of every admission! record gains the field loosen; work land
  refuses a commit that loosens the ratchet to a profile without it`: add
  `loosen: false` to the rights of each admission! record, and `loosen: true`
  only for the profile that may land a commit carrying a Dacc-Loosen trailer; a
  record without the field no longer compiles; the loosen: true of the
  maintainer is itself a grant of rights, and in a project that has no profile
  holding loosen yet nobody can land it normally: it goes into the one bootstrap
  commit of u-1-0-0-admission-approved-through, landed by the maintainer profile
  as DACC_EXECUTOR=<maintainer> cargo dacc work done <w-slug> -m "<TYPE>(scope):
  initial approval of admission rights" --trailer "Dacc-Loosen: initial approval
  of rights at the upgrade" -- dacc.toml doc/admission/<maintainer>.rs, which
  also sets admission_approved_through; that grant counts as landed by this
  landing; optionally set loosen_requires_signature = "true" in dacc.toml to
  require a signed loosening commit (git verify-commit)
- `the minimum supported Rust version is 1.99`: build with Rust 1.99 or newer:
  rust-version of the DACC crates is 1.99 (decision 58), because the rule macro
  for product crates needs proc_macro::Span::local_file; the gate's
  minimum-version tier now runs on 1.99.0, so install that toolchain; set
  channel = "1.99.0" in rust-toolchain.toml, rust-version = "1.99.0" in the
  workspace Cargo.toml and the toolchain of the CI job; expect new lints of the
  newer clippy in a project that denies pedantic, for example assert_is_empty
  (replace assert!(x.is_empty()) by assert_eq!(x, expected) or
  assert_eq!(x.len(), 0), and assert!(!x.is_empty()) by assert_ne!(x.len(), 0));
  the gate runs your own gate_command and clippy, so fix them before the first
  commit
- `knowledge schema: Enforced::Adversarial.tests is NonEmpty<AnchorId>, an
  invariant with status Claimed must have non-empty tests, Guarantee fields are
  private and attack must differ from control, NonEmptyStr rejects strings made
  only of Unicode White_Space`: in doc/invariant records replace tests: &[a, b]
  with tests: nonempty![a, b] (add use dacc_core::nonempty;) inside
  Enforced::Adversarial { bypass, tests }; an empty list there no longer
  compiles; Invariant.tests keeps its &[..] form, but an invariant with status
  Claimed and tests: &[] is refused with E0080, so name at least one test anchor
  or use Planned; write doc/guarantee records only through
  dacc_knowledge::guarantee! with promise, attack, control in this order, and
  give attack and control different anchors (equal anchors fail with E0080);
  build Guarantee values with Guarantee::new and read them through the id(),
  promise(), attack(), control() accessors instead of public fields; a
  NonEmptyStr made only of Unicode white space (U+00A0, U+2003, U+3000 and the
  rest of White_Space) is now refused at compile time like an empty one, so give
  such fields real content; only the tests: inside Enforced::Adversarial {
  bypass, tests } changes to nonempty![...]; the tests: field of invariant!
  itself keeps &[...]; add nonempty to the existing `use dacc_core::{...}` of
  the record; a script that rewrites the first tests: after
  Enforced::Adversarial is enough
- `nothing to commit exits with code 5`: scripts that treat exit code 1 of cargo
  dacc commit, work or slice as nothing-to-commit must check exit code 5
  (refusal code nothing-to-commit); exit code 1 remains a refusal; cargo dacc
  commit now passes --cleanup=strip, so a line starting with # is a comment, not
  a subject
- `a review! is bound to the tree it read: dacc_knowledge::Review gains a
  required field reviewed: Reviewed, where Reviewed::Commit(CommitSha) names the
  commit the reviewer read and Reviewed::Unbound names none; CommitSha::new
  takes 7 to 40 lowercase hexadecimal characters and anything else does not
  compile; ReviewLink gains reviewed: Option<CommitSha>, and dacc and
  dacc_knowledge re-export CommitSha and Reviewed; work land and work done count
  a review of a work above local only when the landed tree is the tree of the
  commit the review names, except for differences in the review records
  (<doc>/review/), the journal (<doc>/journal.toml and <doc>/journal/), the
  files DACC generates and the gate keeps fresh (AGENTS.md, <doc>/workspace.tsv,
  dacc.rules, every dacc.allow) and the paths of the new dacc.toml key
  derived_paths; the refusal codes review-stale (the tree differs from the named
  commit in the paths the message names, or the named commit is not in the
  repository) and review-unbound (the review names no commit) are new; a path
  added to derived_paths is a loosening of the ratchet`: in every existing
  review! record add `reviewed: Reviewed::Unbound,` and add Reviewed to the `use
  dacc_knowledge::{…}` import: a reading written before the tool bound reviews
  to trees names no commit and counts for no new landing (a work landed earlier
  is not landed again, so its old review stays history; a work still in flight
  whose review has the earlier form needs a new review that names a commit); for
  a new review commit the code to be read (or make a dangling commit of the
  working tree with `git add -A && git stash create`), read exactly that commit,
  write `reviewed: Reviewed::Commit(CommitSha::new("<sha>")),` with its hash in
  the record and commit the record before the landing commit; landing compares
  the tree of the landing commit with the tree of the named commit, so a rebase
  that changes only ignored paths keeps the review (the named commit need not be
  an ancestor, but it must exist in the repository: a collected or never fetched
  commit is review-stale), and code changed after the review, or a rebase onto a
  base that changed other paths, makes it stale: commit the code, have it read
  again and record a review that names the new commit; a review with
  Reviewed::Unbound, with no reviewed field (as read from older trees) or with a
  field that does not read as Reviewed::Commit(CommitSha::new("…")) is refused
  with review-unbound; a project that generates files with regen_command lists
  them in dacc.toml as `derived_paths = "site/src other/file"` (space-separated
  files or directories, read from the parent of the landing commit), and every
  path added needs the Dacc-Loosen trailer and, for work land, a profile with
  the loosen right; a project whose commit regenerates files outside the
  built-in list sets derived_paths, and adding it is a loosening landed by the
  maintainer; compiled code finds the commit a review names in REVIEW_LINKS (the
  field reviewed: Option<CommitSha>, None for Reviewed::Unbound)
- `dacc_knowledge::Review has two new required fields, work: WorkRef (the work
  reviewed) and reviewer: Reviewer (Profile(AdmissionRef) for a reader with an
  admission profile, Outside { name } for one without; an outside review is not
  counted as independent by landing), and its field findings changes type from
  NonEmpty<NonEmptyStr> to &[Finding], where Finding is { text: NonEmptyStr,
  state: FindingState } and FindingState is Open or Resolved { note: NonEmptyStr
  }; dacc_knowledge gains Finding, FindingState, Reviewer, ReviewLink and
  Review::has_open_findings, the scan generates the REVIEW_LINKS table (one
  dacc_knowledge::ReviewLink row per review record), and dacc and dacc_knowledge
  re-export the new names`: in every review! record add `work:
  crate::work::w_<slug>,` (the work the reading belongs to) and `reviewer:
  Reviewer::Profile(crate::admission::a_<slug>),` (the admission profile of the
  reader; it must exist under doc/admission) or `reviewer: Reviewer::Outside {
  name: NonEmptyStr::new("name") }` for a reader without a profile, never a
  profile the reader did not hold, and replace `findings: nonempty_str!["text",
  ...]` with `findings: &[Finding { text: NonEmptyStr::new("text"), state:
  FindingState::Resolved { note: NonEmptyStr::new("how it was resolved") } },
  ...]`, using `state: FindingState::Open` for a finding still open (add `use
  dacc_knowledge::{Finding, FindingState, Reviewer};` to the record); a clean
  review has `findings: &[]`; a reading written before the tool tracked it gives
  no answer to which work it belongs to, who held the profile, or whether a
  finding is still open: take the work that produced the reading (the one whose
  outcome names it, else the work that introduced the review type), use
  Reviewer::Outside { name } with the first of the old authors when no admission
  profile existed for the reader, and give old findings the state Resolved with
  a note saying the state was not tracked, or Open for the ones you know are
  still open; the free-text `authors` field is kept; a review of a missing work
  or by an unknown profile does not compile; compiled code finds the reviews of
  a work in REVIEW_LINKS (rows with work, reviewer: Option<AdmissionRef> (None
  for Outside) and has_open_findings)
- `a script of the project that checks the shape of the tree (file length, no
  mod.rs, no part files, tests beside code, number of pub mod) is a rule!
  record: the measure is part of the record, the rule is judged by the build of
  every member that calls check_crate!(), by the gate step rules and by cargo
  dacc status; the measures are FileLines { limit, test_limit }, NoModRs,
  NoPartFiles, TestLocality and PubModCount { max }`: create
  doc/rule/r-<name>.rs: dacc_work::rule!("r-file-size", origin:
  crate::adr::adr_2026_018 (the decision the script was written for), measure:
  dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 }, known: &[]);
  known lists files already over the measure as dacc_work::Known { path:
  "crates/x/src/a.rs", measure: 612, discharge:
  dacc_work::DebtDischarge::ByWork(crate::work::w_split_a) } where the work is
  live (not dropped), raising a measure or a limit is a loosening that needs a
  Dacc-Loosen trailer; add dacc-rules to doc/Cargo.toml and dacc-rules-macro to
  every member that gets RulesEntry::Macro, put
  dacc_rules_macro::check_crate!(); after the module documentation in its lib.rs
  or main.rs, run cargo dacc emit rules, then delete the corresponding checks
  from the script and, when nothing else is left in it, the gate_command key of
  dacc.toml; checks of the content of files (unwrap, impersonal prose, a
  changelog entry beside a corpus change) have no measure: keep them in the
  script or move the lintable ones to workspace lints, and keep gate_command for
  them; the rule applies to every member with RulesEntry::Macro with one limit,
  there is no limit per directory
- `the discharge of a known-debt entry is a typed reference:
  DebtDischarge::ByWork or DebtDischarge::ByDebt; the string discharge of
  decision 55 is gone`: replace every string discharge of a known-debt entry
  with DebtDischarge::ByWork(crate::work::<work>) or, for a debt of the product
  registry, DebtDischarge::ByDebt(crate::debt::<DEBT>) after naming the flat
  debt ids file with the dacc.toml key debt_ids; match on DebtDischarge must
  name both variants; rule_discharges_live takes the product debt status table
  (debt::STATUS) as a third argument; a debt entry discharged by a closed or
  unknown product debt is a build error naming the debt
- `the dacc.toml key wip_limit is renamed to verification_capacity`: rename the
  wip_limit key to verification_capacity in dacc.toml, keeping the value; a
  dacc.toml that still has wip_limit is refused at startup with a message naming
  the new key
- `the ritual is shorter: cargo dacc work done <w-slug> (-m <text> | -F <file>)
  [-- <paths>] lands a work in one commit with one run of the full gate,
  regenerates AGENTS.md, the workspace snapshot and the rule projections, raises
  the attack floor, and closes the slice when the last work lands; the executor
  comes from git config dacc.executor <profile> (DACC_EXECUTOR overrides it);
  cargo dacc status gives the position and the next command`: declare the work
  and its slice first with a commit of its own: cargo dacc work new <w-slug>
  --slice <s-slug> --origin toil --justification <text> --taxon <subsystem of
  your taxonomy.rs> --radius local --title <text> --outcome <text> writes
  doc/work/<w-slug>.rs (radius names are lower case: local, crate, contract,
  persistent, irreversible; a Toil work takes no radius above local); the slice
  file is written by hand; commit with cargo dacc commit -F <file> -- <paths>
  (untracked files are included only when named); then cargo dacc work done
  <w-slug> -F <file> -- <paths> with the content, naming directories and files,
  never target; a Toil work declares a radius no higher than Local; the tree
  must hold the admission record of the executor in the PARENT commit, a refusal
  landing-denied or unlanded-grant means the profile or its grant is not in
  force there
- `the workspace is described to the registry: cargo dacc emit workspace writes
  the snapshot doc/workspace.tsv (members, edges, lint inheritance, build
  scripts), a component! record in doc/component/c-<member>.rs places every
  member in a subsystem and a team, and the gate steps workspace and rules judge
  the snapshot and the rule projections; once the snapshot exists, a member
  without a component! record does not compile the registry`: run cargo dacc
  emit workspace and cargo dacc emit rules and commit doc/workspace.tsv,
  dacc.rules and the dacc.allow files they write (cargo dacc emit all writes
  only AGENTS.md, and commit or work done regenerate the others); write one
  record per member: dacc_work::component!("c-pilot-b-core", member:
  crate::workspace::pilot_b_core (the package name with underscores), subsystem:
  taxon!(Subsystem, Core), owner: taxon!(Team, Maintainers), rules:
  RulesEntry::Macro or RulesEntry::Exempt { reason: NonEmptyStr::new("...") })
  with use dacc_work::RulesEntry; Subsystem and Team come from the project
  taxonomy.rs; Macro requires dacc_rules_macro::check_crate!(); in the root of
  the member and the dependency dacc-rules-macro in its Cargo.toml, Exempt needs
  only a reason; a project without rule! records can mark every member Exempt;
  cargo dacc ls and show do not know component and rule yet, read doc/component
  and doc/rule with ripgrep
<!-- /dacc:upgrade-notes -->

### DACC declares L4 of its own subsystems

The six subsystems of DACC (access, cli, knowledge, methodology, scan, work)
declare level L4 in `doc/level`, and the gate step `levels` checks every
requirement of L1 to L4 against the tree. `dacc.toml` of DACC sets
`debt_capacity` and `verification_capacity` explicitly, as L3 and L4 require.

## 0.6.0 — 2026-10-07

### Upgrade notes

Generated by `cargo dacc upgrade 0.5.2 0.6.0` from the `upgrade!` registry (see
`adr-2026-044`):

- `decisions and specifications carry a norm marker`: add `introduces_norm:
  false` to every `adr!` and `rfc!` record; mark it `true` where a document
  declares a norm, and record an obligation or land a `Decision`/`Specification`
  work for it.
- `the obligation discharge condition is a typed predicate`: rename the
  `discharged_when` field of every `obligation!` record to `discharge:
  Discharge::ByObligation`, `ByDecision(AdrRef)` or `BySpecification(RfcRef)`.
- `work land requires the landing right`: set `DACC_EXECUTOR` to an admission
  profile with `landing: true` before `cargo dacc work land`; a profile without
  the landing right is refused with `landing-denied`.

### Obligations are reconciled by computation

The obligation discharge condition is a typed predicate (`Discharge`) rather
than free text, and the gate reconciles obligations with norms in both
directions: every obligation has a work that discharges it, and every decision
or specification that declares a norm has an executor or a recorded obligation.

### The landing right is enforced

`work land` now checks the executor's admission profile for the `landing`
right, closing the gap where the right was declared but never read.

### The drift index counts real drift

`cargo dacc drift` and `cargo dacc metrics` scan only `crates/` and skip
`*_tests.rs` files, so the drift index reports real orphaned anchors rather
than test fixtures.

## 0.5.2 — 2026-10-04

### Upgrade notes

The published API of the `dacc-*` crates is unchanged. The whole public surface —
the crate descriptions, READMEs, crate docs, the changelog, and the GitHub docs
(`README`, `CONTRIBUTING`, `SECURITY`, `DACC.md`, `GUARANTEES.md`) — is now in
English, without internal jargon.

## 0.5.1 — 2026-10-03

### Upgrade notes

Generated by `cargo dacc upgrade 0.5.1` from the `upgrade!` registry (see
`adr-2026-044`):

- `journal import lands only what is attested`: name each landing: `--land
  <work>` for the last commit carrying its trailer, `--land <work>=<commit>`
  for a named commit; without `--land` the import refuses and names the
  candidates.
- `a version drift between the tool and the tree is refused`: install the tool
  at the version the tree pins in its `Cargo.lock`; the mutating commands and
  the gate answer `tool-version-drift` until the two agree.

The published API of the `dacc-*` crates is unchanged. Two new refusals: `work
land` names no test for a `--red-before` subject that is not a test of the
commit tree (`red-before-unknown`), and `slice close` refuses a slice whose
obligation is not yet fulfilled (`obligation-not-redeemed`).

### Importing history now requires confirmation

`cargo dacc journal import` no longer guesses where a finished piece of work
should be recorded: it records a landing only where a person confirmed it.
`--land <work>` records it at the last commit that names the work; `--land
<work>=<commit>` names the commit directly. Without a confirmation the import
refuses with `import-unattested` and lists the candidates.

### The tool and the project agree on the version

The mutating commands and the gate compare the installed tool's version with
the version the project pins in its `Cargo.lock` and refuse a mismatch with
`tool-version-drift`, naming both versions and how to fix it. A project without
a lock file is not checked; the read-only commands still answer.

### Clearer proofs and closures

`work land` treats a `--red-before` subject strictly as a test: the name must
match a real test function, otherwise the answer is `red-before-unknown`.
`slice close` reads the registry's obligations and refuses with
`obligation-not-redeemed` until a landed piece of work fulfills the obligation
the slice carries. `msg-check` accepts `Revert "…"` and checks the message it
reverts, including nested wrappers.

## 0.5.0 — 2026-10-02

### Upgrade notes

The published API of the `dacc-*` crates is unchanged. Machine consumers of the
CLI should read two answer changes: `ls --format json` carries honest
`shown`/`total`/`truncated` fields instead of a constant `truncated`, and every
refusal in `--format json` — including `work` commands — answers
`{"schema": "dacc-error", "legitimate": true, …}` instead of plain text.

### Agents can take the next task

`cargo dacc work next [--format json]` admits the next planned piece of work of
an open slice and records its start under the journal lock. The `wip_limit`
setting in `dacc.toml` refuses to exceed the limit with the `wip-limit` code
and names the works already in flight; when there is nothing to take, the
answer is `nothing-to-take`.

### The debt ratchet

`dacc_scan::declare_baseline!` and `dacc_scan::baseline::ratchet` implement
decision 40: a check declares its known debt as a list of violations with
frozen sizes, and any change — a new violation, growth, a silent shrink, or a
removed entry — is a build error that demands an explicit decision. The
file-size budget test is the first user of the mechanism.

### Honest answers

Map counters name every journal stage, including `landed from history`; an
argument error names the argument; `where` and `refs` read records by field
values with comments stripped, so a mention in a comment no longer links
records; string literals parse real escape sequences. A failed journal commit
rolls back the file and the git index, and the journal lock waits briefly
before refusing.

## 0.4.0 — 2026-10-01

### Upgrade notes (breaking)

Generated by `cargo dacc upgrade 0.4.0` from the `upgrade!` registry (see
`adr-2026-044`):

- `scan_journal now takes two paths`: pass `journal.toml` and `journal/` as two
  paths in `build.rs` instead of one directory.
- `the journal is one append-only record`: no migration — `journal.toml` is an
  `[[events]]` array, `journal/` stays frozen history.
- `work start no longer writes a commit`: the ceremony is `commit` + `work
  land`; `work start` only validates.

### Proofs that a test really failed before the fix

`work land` accepts `--red-before`, `--mutation-proof` and `--anti-vacuum`
(w-evidence-kinds, w-evidence-land): each kind names its subject in the landed
event, and the subject cannot be empty. A defect fix or an irreversible change
is refused without a `--red-before` proof; the refusal code is
`red-before-required`.
