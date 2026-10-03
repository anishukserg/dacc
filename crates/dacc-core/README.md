# dacc-core

Shared types and macros for [DACC](https://github.com/anishukserg/dacc): references to
documents, non-empty strings and lists, change reversibility, and the taxonomy.

The crate holds neither the document schema nor the work schema — only what both
layers need. It has no dependencies: both the code-marker attribute and the registry
scan (which runs in `build.rs`) depend on it.

- **Document references** — `AdrRef`, `RfcRef`, `SliceRef`, `WorkRef` and the rest are
  not built by hand: the registry scan generates the constants, so a reference to a
  document that does not exist does not compile.
- **`NonEmpty` and `NonEmptyStr`** — an empty list or an empty string is impossible to
  write where it would mean nothing.
- **`BlastRadius`** — the radius of a change, measured by how hard it is to undo; it
  determines how independent the reviewer must be.
- **`declare_taxonomy!` and `taxon!`** — the values of your project's taxonomy axes;
  a typo in a value is a compile error.
- **`date!`** — a date in `const` context; a date that does not exist does not compile.

For the methodology, the guarantees, and the other crates, see the
[repository](https://github.com/anishukserg/dacc#readme).

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).
