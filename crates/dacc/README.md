# dacc

The facade crate of [DACC](https://github.com/anishukserg/dacc) — a single entry
point: the public surface of the knowledge and work layers with one `cargo add dacc`.

- **One dependency** instead of `dacc-core`, `dacc-knowledge`, `dacc-work`, `dacc-scan`,
  `dacc-access`, `dacc-journal`, `dacc-rules` and `dacc-derive` — the names are re-exported in
  one namespace.
- **The macros** (`adr!`, `rfc!`, `work!`, `slice!`, `thrust!`, `guarantee!`,
  `limitation!`, `upgrade!`, `level!`, `admission!`, `declare_taxonomy!`, …) are
  re-exported too. Their `$crate` resolves to the source crate by path, so a registry
  is written against `dacc` alone; only `date!` also needs `chrono` as a dependency.

```rust
use dacc::{adr, nonempty_str, taxon};
```

**A registry on the facade alone.** The registry crate depends on `dacc` and `chrono`
(`dacc` is also its build dependency) and on nothing else. Its `build.rs` calls
`dacc::emit_registry` and, for the code markup, `dacc::emit_markup`; its `lib.rs` is two
lines:

```rust,ignore
dacc::check_crate!();
include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs"));
```

`dacc-registry.rs` includes every file the scan generates, so a file added in a later
release does not change `lib.rs`. The records are written `dacc::work!(…)` with
`use dacc::{…}`, and the code markup is `#[dacc::doc_anchor(id = "…")]`. The two
entry points of the facade make the generated code name the layers through a hidden
module of this crate; the `dacc_scan` functions with the same names keep the direct
layer names, and a registry that depends on the layer crates keeps building as before.
The frozen sample of this form is
[examples/frozen-facade](https://github.com/anishukserg/dacc/tree/master/examples/frozen-facade).

The crates are split by layer: the knowledge layer
([dacc-knowledge](https://github.com/anishukserg/dacc/tree/master/crates/dacc-knowledge)),
the work layer ([dacc-work](https://github.com/anishukserg/dacc/tree/master/crates/dacc-work)),
the journal ([dacc-journal](https://github.com/anishukserg/dacc/tree/master/crates/dacc-journal)),
the scan ([dacc-scan](https://github.com/anishukserg/dacc/tree/master/crates/dacc-scan)),
the export ([dacc-access](https://github.com/anishukserg/dacc/tree/master/crates/dacc-access)).
