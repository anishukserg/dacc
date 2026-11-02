# dacc-scan

The registry scan of [DACC](https://github.com/anishukserg/dacc) for the document
crate's `build.rs`: it reads the document files and writes to `OUT_DIR` the code that
the crate includes with `include!`.

`emit_registry` writes `dacc-registry.rs` beside the modules: one `include!` for every
generated file, so the crate's `lib.rs` includes everything with one line,
`include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs"));`, and a file the scan adds later
does not change it. The older list of `include!` lines keeps working. The generated code
names the layer crates directly; a registry that depends only on the
[dacc](https://github.com/anishukserg/dacc/tree/master/crates/dacc) facade calls
`dacc::emit_registry` and `dacc::emit_markup`, which choose a mode that names them through
the facade.

- **Decisions and specifications** — `scan_decisions`, `scan_specs`, `emit_refs`,
  `emit_spec_refs`: the reference-constant modules, the document lists, and the
  constant checks that compare the scan against the compiler.
- **Code anchors** — `scan_anchors` and `anchors::emit_anchor_refs`: a constant for
  every `#[doc_anchor]` in the product sources; remove an anchor and the references
  from decisions stop compiling.
- **The plan** — `plan::scan_plan`, `plan::emit_plan`, `plan::emit_work_checks`:
  goals, slices, work items and the radius check.
- **The journal** — `journal::scan_journal`: the fold of events; a broken transition
  is a compile error naming the event file.

A document's file name must match its identifier, and a missing directory is a build
error rather than an empty registry. The generated code is documented and passes the
product's strict lint profile.

A sample `build.rs` —
[examples/demo-doc/build.rs](https://github.com/anishukserg/dacc/blob/master/examples/demo-doc/build.rs).

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).
