# Contributing

DACC runs its own work by its own methodology: every commit has a basis in the plan,
and every commit passes the gate. That is the order of participation. The gate has
tiers: a commit of code passes the commit tier, a commit whose paths are all registry
records passes the shorter records tier (the same checks of form and freshness, and
the checks of the registry crate and the crates that depend on it), and landing a work
passes the full tier; before a push `cargo dacc push-check` (from 1.2.0) judges the commits being pushed.

## Questions and problems

Open an [issue](https://github.com/anishukserg/dacc/issues): a bug, an unclear place in
[DACC.md](DACC.md) or [GUARANTEES.md](GUARANTEES.md), or a mechanism that does not work
for you — the last is the most valuable. For vulnerabilities — not in issues, but
privately, as described in [SECURITY.md](SECURITY.md).

## Pull request

A pull request is a proposal, and it is not merged by the merge button (decision 18):

- a commit in `master` must carry a basis trailer — a work from the plan in
  [doc/work](doc/work), and the plan is kept by the maintainer;
- squash and rebase on GitHub give commits new hashes, while the work journal refers to
  commits by hash.

The maintainer moves the change in with a commit by the rules, names you in a
`Co-authored-by` trailer, and closes the pull request with a link to that commit. There is no CI:
run `cargo dacc gate --full` yourself — its findings are better fixed before the move.

## What reaches `master`

What is checked is what is pushed (decision 83): `cargo dacc push-check` judges the
commits being pushed — messages, journal landings, external names, dependencies against
a fresh advisory database — and writes a verdict per commit. The pre-push hook is plain
`sh` and git: it only reads the verdicts and refuses a commit without one of the current
tool version. There is no server-side check: a push with `--no-verify` is not caught
(limitation `l-no-server-check`). An outside change comes only as a pull request; the
maintainer takes it in after the local gate and `push-check`: what was checked is what is
pushed.

## Build and check

Development uses the toolchain from [rust-toolchain.toml](rust-toolchain.toml). The
gate also needs the minimum-version toolchain from `rust-version` in
[Cargo.toml](Cargo.toml), [cargo-nextest](https://nexte.st) (the gate runs the tests
with `cargo nextest run`; without it the gate refuses, it does not fall back to
`cargo test`: `cargo install --locked cargo-nextest`) and
[cargo-deny](https://github.com/EmbarkStudios/cargo-deny) with the vulnerability
database downloaded.

```bash
cargo test --workspace
cargo run -p dacc-cli -- gate
```

The gate counts the adversarial doctests that passed (those declared `compile_fail`).
In [dacc.toml](dacc.toml) `doctest_floor` is an exact number: the gate refuses both
fewer attacks (one was removed or did not run) and more (the number is stale), and the
count must be the same on the development toolchain and on the minimum supported
version. When you add or remove an attack, set `doctest_floor` to the number the gate
reports. A project that does not set the key gets a default lower bound of 20.

`tests_floor` is a lower bound on the number of passed tests of a full run (a landing,
`gate --full`): a runner or an alias that runs no test falls below it and the step refuses.
Adding tests needs no edit; if you remove tests on purpose, lower the key with a
`Dacc-Loosen` trailer.

## Fast builds and a small `target/`

Builds are sped up by [sccache](https://github.com/mozilla/sccache) and stale
artifacts are reclaimed by [cargo-sweep](https://github.com/holmgr/cargo-sweep).
Both are local developer tools, not crate dependencies, so they are configured per
machine — never in the repository. A committed `rustc-wrapper` would break the builds
of anyone without sccache.

`sccache` — a compiler cache that survives `cargo clean` and toolchain switches.
Point it at a cache directory and let cargo wrap rustc with it
(`~/.cargo/config.toml`):

```toml
[build]
rustc-wrapper = "/usr/bin/sccache"

[env]
SCCACHE_DIR = "/path/to/sccache-cache"
```

Do not combine `-C target-cpu=native` in `rustflags` with sccache: the cache key
then depends on the machine's CPU, and a cache written on one machine can be
reused incorrectly on another.

`cargo-sweep` — reclaims build artifacts by age or by toolchain:

```bash
cargo sweep --time 1      # remove artifacts not built in the last day
cargo sweep --installed   # remove artifacts of toolchains no longer installed
cargo sweep --dry-run     # show what would be removed without deleting
```

In this repository the build directories that dacc builds in are swept by dacc itself:
`dacc.toml` sets `sweep_keep_days = "3"`, and the gate, `cargo dacc run` and
`cargo dacc sweep [--dry-run]` remove what no build of dacc used within three days (see the
README of `dacc-cli`). Do not use `cargo sweep --time` on those directories: it judges by
`atime`, which a `noatime` mount never updates, so it removes units a build still needs.

Dependency debug info is reduced in dev builds (`[profile.dev.package."*"]`
`debug = 1` in [Cargo.toml](Cargo.toml)); a rebuild after `cargo clean` therefore
produces a markedly smaller `target/`. `cargo-sweep` removes artifacts by age
(`--time N` deletes only what is older than N days, so `--time 0` deletes
nothing); to empty `target/` entirely use `cargo clean`.

## Rules about code form in DACC's own crates

DACC's own crates call `check_crate!()` and are judged by the rules in `doc/rule`
(decision 60). The macro's ratchet is strict in both directions, and the `cargo dacc`
tool is built from these very crates — so when a file shrinks below its recorded debt
entry, the tool cannot be built to regenerate the projection. Products do not hit
this: they use the tool as an installed binary. In DACC it is held by discipline:

1. lower the entry's `measure` in `doc/rule/<rule>.rs` (or remove the entry when the
   file is back in budget);
2. make the same edit by hand in the crate's `dacc.allow` so the workspace builds;
3. run `cargo dacc emit rules --check` — it must report the projections fresh.

## Commits

The rules are decision 8, [doc/adr/adr-2026-008.rs](doc/adr/adr-2026-008.rs):

- the subject is a type in square brackets, then the scope in parentheses, then a colon
  and the gist; the type is from `FEAT FIX REFACTOR TEST DOCS ADR PLAN CHORE`, the
  scope is a subsystem from [doc/taxonomy.rs](doc/taxonomy.rs) in lowercase; at most 72
  characters and no trailing period. Examples are in `git log` of this repository;
- the trailer `Dacc-Work: w-slug` names a work that exists in the commit tree; a
  slice-closing commit carries `Dacc-Slice: s-slug`; a commit whose `Dacc-Work`
  trailers all name research (`Inquiry`) works may change only the registry
  directory and `*.md` files, and any other path is refused with `inquiry-lands-code`;
- a commit goes through `cargo dacc commit -F <message> -- <paths>`: the pre-commit
  hook runs the gate on the commit tree (the records tier when every path is a registry
  record, `--commit-tier` asks for the commit tier), commit-msg checks the message;
- before a push run `cargo dacc push-check [<remote>]`; the pre-push hook reads its
  verdicts (`--tip <rev>` names the tip to judge) and checks nothing itself;
- hooks are installed by `cargo run -p dacc-cli -- hooks install`. The same command
  writes the `dacc-journal` merge driver into `.gitattributes` and into this
  repository's local git config. The work journal is append-only, and git's built-in
  line merge corrupts it when two branches append at once; the driver appends the
  second branch's events after the first's. The driver setting does not travel with a
  clone, so run `hooks install` in every clone — without it git shows an ordinary
  conflict instead of merging the journal.

A work's state is not a field but the journal (decision 15): `cargo dacc work next`
takes the next task and writes its `started` event, `cargo dacc work land <w-slug>`
lands it, `cargo dacc slice close <s-slug>` closes a slice. A work taken with `next` is
claimed by a git ref under `refs/dacc/claims`, so two linked worktrees of one
repository do not take the same work. A work that fixes a defect (origin `Divergence`)
or makes an irreversible change lands only with `--red-before <binary>::<test>`: the
command runs that test on the parent commit with the commit's test files laid over it
and refuses unless it fails there, so the test must live in a test file (`tests/`,
`tests.rs` or `*_tests.rs`). If a merge leaves a duplicated event in the journal,
`cargo dacc journal void` repairs the fold by appending a `void` event.

## Release

Run `tools/release/check` until it prints `RELEASE CHECK: OK`. It runs on the clean
tree of the release commit and checks: `cargo semver-checks` against the last release,
`cargo publish --workspace --dry-run --locked`, the packaged files against the local
list of external names, the date of the CHANGELOG heading and the changed proc-macro
crates named in the CHANGELOG. It publishes and pushes nothing.

Only the owner then runs these commands: move the tag `v<version>` to the release
commit, `cargo publish` of the crates, push of the history and the tag to GitHub.

Semver: 1.1 breaks the Rust API of 1.0, and every failed check of semver-checks is
named in its Upgrade notes. From 1.2 a minor release has no break and semver-checks is
clean; a break comes only in 2.0, where the check again asks that it is named.

## License

By sending a change, you agree to distribute it under [Apache License 2.0](LICENSE),
like the rest of the project.
