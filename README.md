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

[dacc](crates/dacc) — facade · [dacc-core](crates/dacc-core) · [dacc-knowledge](crates/dacc-knowledge) · [dacc-work](crates/dacc-work) · [dacc-scan](crates/dacc-scan) · [dacc-derive](crates/dacc-derive) · [dacc-journal](crates/dacc-journal) · [dacc-access](crates/dacc-access) · [dacc-cli](crates/dacc-cli)

## Quick start

```bash
cargo test --workspace              # tests and doctests
cargo run -p dacc-cli -- gate       # the commit gate; needs cargo-nextest installed
```

For details on building, the gate and commits — [CONTRIBUTING.md](CONTRIBUTING.md).

## Contributing

How to propose a change — [CONTRIBUTING.md](CONTRIBUTING.md); vulnerabilities —
privately, [SECURITY.md](SECURITY.md). License — [Apache-2.0](LICENSE).

