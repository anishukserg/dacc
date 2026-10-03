# dacc-journal

The work-layer journal of [DACC](https://github.com/anishukserg/dacc): the event
format, the transition rules, and the fold into work and slice states.

- **An event is a file** in a flat TOML subset:
  `doc/journal/<w-slug|s-slug>/<timestamp>-<event>.toml`. Events: `started`, `gate`,
  `landed`, `abandoned`, `closed`. An event file is never edited or deleted after it
  is committed.
- **The transition rules** — no events → `started` → `landed` or `abandoned`;
  `landed` requires a `gate` event for the same tree; a closed slice carries no
  unfinished work.
- **No dependencies.** Both the registry scan (at build time) and the `cargo dacc`
  command (in the hook) use this crate, so they share one transition rule set.

DACC's own journal — [doc/journal](https://github.com/anishukserg/dacc/tree/master/doc/journal).

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).
