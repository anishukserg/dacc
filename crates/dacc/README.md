# dacc

The facade crate of [DACC](https://github.com/anishukserg/dacc) — a single entry
point: the public surface of the knowledge and work layers with one `cargo add dacc`.

- **One dependency** instead of `dacc-core`, `dacc-knowledge`, `dacc-work`, `dacc-scan`,
  `dacc-access`, `dacc-journal` — the names are re-exported in one namespace.
- **The macros** (`adr!`, `rfc!`, `work!`, `slice!`, `thrust!`, `guarantee!`,
  `limitation!`, `upgrade!`, `level!`, `admission!`, `declare_taxonomy!`, …) are
  re-exported too. Their `$crate` resolves to the source crate by path, so a registry
  is written against `dacc` alone; only `date!` also needs `chrono` as a dependency.

```rust
use dacc::{adr, nonempty_str, taxon};
```

The crates are split by layer: the knowledge layer
([dacc-knowledge](https://github.com/anishukserg/dacc/tree/master/crates/dacc-knowledge)),
the work layer ([dacc-work](https://github.com/anishukserg/dacc/tree/master/crates/dacc-work)),
the journal ([dacc-journal](https://github.com/anishukserg/dacc/tree/master/crates/dacc-journal)),
the scan ([dacc-scan](https://github.com/anishukserg/dacc/tree/master/crates/dacc-scan)),
the export ([dacc-access](https://github.com/anishukserg/dacc/tree/master/crates/dacc-access)).
