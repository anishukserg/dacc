# dacc

The facade crate of [DACC](https://github.com/anishukserg/dacc) — a single entry
point: the public surface of the knowledge and work layers with one `cargo add dacc`.

- **One dependency** instead of `dacc-core`, `dacc-knowledge`, `dacc-work`, `dacc-scan`,
  `dacc-access`, `dacc-journal` — the names are re-exported in one namespace.
- **The macros** (`adr!`, `rfc!`, `work!`, `slice!`, `thrust!`, `declare_taxonomy!`, …)
  are also re-exported; their `$crate` is the source crate, so the concrete crates
  remain dependencies when you write a registry.

```rust
use dacc::{adr, nonempty_str, taxon};
```

The crates are split by layer: the knowledge layer
([dacc-knowledge](https://github.com/anishukserg/dacc/tree/master/crates/dacc-knowledge)),
the work layer ([dacc-work](https://github.com/anishukserg/dacc/tree/master/crates/dacc-work)),
the journal ([dacc-journal](https://github.com/anishukserg/dacc/tree/master/crates/dacc-journal)),
the scan ([dacc-scan](https://github.com/anishukserg/dacc/tree/master/crates/dacc-scan)),
the export ([dacc-access](https://github.com/anishukserg/dacc/tree/master/crates/dacc-access)).
