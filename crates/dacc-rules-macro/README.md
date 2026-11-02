# dacc-rules-macro

The `check_crate!()` macro of [DACC](https://github.com/anishukserg/dacc): the tree-shape
rules checked while the crate compiles.

```rust,ignore
// in the crate root
dacc::check_crate!();
```

- **One verdict code.** The macro runs `dacc-rules` on the crate directory with the
  workspace `dacc.rules` and the crate's `dacc.allow` over the directory of the file with the
  call (`src/`, or the crate directory for a root like `lib.rs`) and the crate's `tests/`, `benches/`, `examples/` and `build.rs`; every line of the verdict becomes a
  `compile_error!`, word for word as the gate prints it.
- **Knows its member.** The crate name is the package name cargo gives the compiler
  (`CARGO_PKG_NAME`), so a rule limited to `members` applies only in the crates whose package name its patterns select; without the
  name such a rule is a compile error, never a silent pass.
- **Strict ratchet.** A violation without an entry, a measure above the entry, a measure
  below it and a stale entry all fail the build.
- **Edits are tracked.** The projections are included with `include_bytes!`, so rustc reruns
  the check when one changes.
- **Packaged crates are not re-judged.** When `Cargo.toml.orig` is in the crate directory
  (`cargo package` always writes it, a source checkout never has it), the macro expands to
  nothing: the rules guard the producer's tree and its gate enforces them at publish time, so a
  consumer building the dependency from a registry is never failed by it. In a source tree a
  missing `dacc.rules` is still a compile error.
- **Quiet and fail-closed.** No output, no `cargo::warning`; a missing or malformed
  `dacc.rules` is a compile error that says to run `cargo dacc emit rules`.

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).
