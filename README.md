# DACC

**Docs as Compiled Code** — a methodology and Rust crates where decisions,
specifications and the work plan are code: a reference to a document is a path to a
constant, and a dangling reference does not compile.

[![crates.io](https://img.shields.io/crates/v/dacc?label=crates.io&color=blue)](https://crates.io/crates/dacc)
[![gate](https://github.com/anishukserg/dacc/actions/workflows/gate.yml/badge.svg)](https://github.com/anishukserg/dacc/actions/workflows/gate.yml)
[![coverage](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fanishukserg%2Fdacc%2Fcoverage-badge%2Fcoverage.json&label=coverage)](https://github.com/anishukserg/dacc/actions/workflows/coverage.yml)
[![mutants](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fanishukserg%2Fdacc%2Fmutation-badge%2Fmutation.json&label=mutants)](https://github.com/anishukserg/dacc/actions/workflows/mutation.yml)

## Where to start

- [GUARANTEES.md](GUARANTEES.md) — what is guaranteed and how; read this first.
- [DACC.md](DACC.md) — the methodology: layers, invariants, adoption levels.
- [doc](doc) — DACC's own registry: decisions, specifications, plan and journal,
  written by its own rules.

## Crates

[dacc](crates/dacc) — facade · [dacc-core](crates/dacc-core) · [dacc-knowledge](crates/dacc-knowledge) · [dacc-work](crates/dacc-work) · [dacc-rules](crates/dacc-rules) · [dacc-rules-macro](crates/dacc-rules-macro) · [dacc-scan](crates/dacc-scan) · [dacc-derive](crates/dacc-derive) · [dacc-journal](crates/dacc-journal) · [dacc-access](crates/dacc-access) · [dacc-cli](crates/dacc-cli)

## Quick start

To keep a Rust project by DACC you need its git repository with at least one commit, a compiler
not older than the `rust-version` of DACC, and the tool with the two programs its gate runs:

```bash
cargo install --locked --git https://github.com/anishukserg/dacc dacc-cli
# or a released version from crates.io; <version> is the release you want:
cargo install --locked dacc-cli --version <version>
cargo install --locked cargo-nextest cargo-deny
cd your-project
cargo dacc init                     # the registry, dacc.toml, AGENTS.md and the first records
```

A project whose `dacc.toml` sets `gate_command` runs its own command in place of the cargo steps of
the gate, tests included, so it does not need `cargo-nextest`.

`init` makes the registry a member of the workspace of your `Cargo.toml` — it adds one line to
`members`, adds a `[workspace]` section to a package manifest that has none, or writes a virtual
workspace when there is no manifest — and prints the tree it wrote and the command that lands the
first work. A refusal writes nothing, and `--dry-run` names the same paths without writing:

```text
.
├── + AGENTS.md
├── + Cargo.lock
├── ~ Cargo.toml
├── + dacc.toml
└── doc
    ├── + Cargo.toml
    ├── admission/a-owner.rs, adr/…, rfc/…, thrust/…, slice/…, work/…
    └── + build.rs, lib.rs, taxonomy.rs
next, land the first work and then install the hooks:
  DACC_EXECUTOR=a-owner cargo dacc work done w-adopt-dacc -m '[CHORE](core): start the project registry' --trailer 'Dacc-Loosen: …' -- Cargo.toml Cargo.lock dacc.toml AGENTS.md doc
  cargo dacc hooks install
```

Run the printed command as it is, then `cargo dacc hooks install`; from then on a commit goes
through `cargo dacc commit` and a piece of work lands with `cargo dacc work done`. The records
`init` writes are drafts in English: rewrite the decision and the specification for your project.
The landing runs the full gate tier, so the project needs `rust-version` in its `Cargo.toml` and a
`deny.toml`; `init` names what is missing and does not write them. To work on DACC itself, read
[CONTRIBUTING.md](CONTRIBUTING.md).

The printed command lands under the profile `a-owner`, which names you through git `user.name`, so run it yourself; an agent lands later work under its own profile, an `admission!` record you land with a `Dacc-Loosen` trailer. The first slice stays open until its specification has an `Enforced` `invariant!` record with a live `enforced_by` anchor and a `tests` anchor, and `cargo dacc status` says so. The registry does not call `dacc::check_crate!()` yet: the call needs `dacc.rules`, which `cargo dacc emit rules` writes once `cargo dacc emit workspace` has run and every member has a `component!` record.

If you let an agent land work in Claude Code's auto mode, know that the mode judges every command
itself and may refuse the landing command. You, the owner of the project, can allow it in your own
Claude Code settings with the rules `Bash(cargo dacc work done *)` and
`Bash(DACC_EXECUTOR=* cargo dacc work done *)`. A rule is matched against the whole command, so run
the landing as one command, without a chain of `&&`, `;` or a pipe. Whether to add the rules, and
the edit of the settings, are yours: an agent does not change them.

## Moving an existing registry to a new release

The steps between two releases are shipped with the tool, so `cargo dacc upgrade` needs no registry
and works in any directory. The tool of the release you move to must be installed first:

```bash
cargo install --locked dacc-cli --version <version>
cargo dacc --version                # the tool, and the dacc-work that Cargo.lock of the tree pins
cargo dacc upgrade                  # without words: the steps from that pin up to the tool
cargo dacc show <id>                # one step in full, by the id the list prints
```

The list puts the steps that need an action from the project first, with their `how` text while
they fit in 8 KB (`--full` lifts the cap, and `cargo dacc show <id>` gives one text), and the rest
one line each. It runs from the version `Cargo.lock` pins, so read it before the pin of the
registry is raised: once the pin equals the tool, the range is empty. `cargo dacc upgrade
<from> <to>` names the range itself. A tool works with a tree of its own major that pins a version
not older than 1.1.0 and not newer than the tool; `cargo dacc --version` says which of these holds.
[doc/upgrade/GUIDE.md](doc/upgrade/GUIDE.md) is a route through the steps of the move from 0.5.2 to
1.0.0; when it disagrees with the output of `cargo dacc upgrade`, the output wins.

## Contributing

How to propose a change — [CONTRIBUTING.md](CONTRIBUTING.md); vulnerabilities —
privately, [SECURITY.md](SECURITY.md). License — [Apache-2.0](LICENSE).

