# dacc-rules-macro

The `check_crate!()` macro of [DACC](https://github.com/anishukserg/dacc): the tree-shape
rules checked while the crate compiles.

```rust,ignore
// in the crate root
dacc::check_crate!();
```

- **One verdict code.** The macro runs `dacc-rules` on the crate directory with the
  workspace `dacc.rules` and the crate's `dacc.allow` over the directory of the file with the
  call (`src/`, or the crate directory for a root like `lib.rs`) and the crate's `tests/`; every line of the verdict becomes a
  `compile_error!`, word for word as the gate prints it.
- **Strict ratchet.** A violation without an entry, a measure above the entry, a measure
  below it and a stale entry all fail the build.
- **Edits are tracked.** The projections are included with `include_bytes!`, so rustc reruns
  the check when one changes.
- **Quiet and fail-closed.** No output, no `cargo::warning`; a missing or malformed
  `dacc.rules` is a compile error that says to run `cargo dacc emit rules`.

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).
