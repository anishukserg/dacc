# Contributing

DACC runs its own work by its own methodology: every commit has a basis in the plan,
and every commit passes the gate. That is the order of participation.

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
`Co-authored-by` trailer, and closes the pull request with a link to that commit. CI
checks the pull request with the same gate — its findings are better fixed before the
move.

## Branch protection

`master` is protected by GitHub rules (decision 32): direct writes without a CiGate
verdict are prevented, not just detected after the fact.

- a direct write to `master` is forbidden — a change enters only as a checked commit;
- merging requires the gate to pass in CI (decision 18): the `gate` status check is
  required before merge;
- force-push and branch deletion are forbidden; branches must be up to date with
  `master`.

The maintainer configures this: GitHub → Settings → Branches → branch protection for
`master` — require status checks (`gate`), require branches to be up to date, forbid
force-push and direct writes.

## Build and check

Development uses the toolchain from [rust-toolchain.toml](rust-toolchain.toml). The
gate also needs the minimum-version toolchain from `rust-version` in
[Cargo.toml](Cargo.toml) and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
with the vulnerability database downloaded.

```bash
cargo test --workspace
cargo run -p dacc-cli -- gate
```

## Fast builds and a small `target/`

Builds are sped up by [sccache](https://github.com/mozilla/sccache) and stale
artifacts are reclaimed by [cargo-sweep](https://github.com/holmgr/cargo-sweep).
Both are local developer tools, not crate dependencies, so they are configured per
machine — never in the repository. A committed `rustc-wrapper` would break CI,
which has no sccache installed.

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

Dependency debug info is reduced in dev builds (`[profile.dev.package."*"]`
`debug = 1` in [Cargo.toml](Cargo.toml)); a rebuild after `cargo clean` therefore
produces a markedly smaller `target/`. `cargo-sweep` removes artifacts by age
(`--time N` deletes only what is older than N days, so `--time 0` deletes
nothing); to empty `target/` entirely use `cargo clean`.

## Commits

The rules are decision 8, [doc/adr/adr-2026-008.rs](doc/adr/adr-2026-008.rs):

- the subject is a type in square brackets, then the scope in parentheses, then a colon
  and the gist; the type is from `FEAT FIX REFACTOR TEST DOCS ADR PLAN CHORE`, the
  scope is a subsystem from [doc/taxonomy.rs](doc/taxonomy.rs) in lowercase; at most 72
  characters and no trailing period. Examples are in `git log` of this repository;
- the trailer `Dacc-Work: wNNNN` names a work that exists in the commit tree; a
  slice-closing commit carries `Dacc-Slice: sNNNN`;
- a commit goes through `cargo dacc commit -F <message> -- <paths>`: the pre-commit
  hook runs the gate on the commit tree, commit-msg checks the message;
- hooks are installed by `cargo run -p dacc-cli -- hooks install`.

A work's state is not a field but the journal: `cargo dacc work start` and `land`,
`cargo dacc slice close` (decision 15).

## License

By sending a change, you agree to distribute it under [Apache License 2.0](LICENSE),
like the rest of the project.
