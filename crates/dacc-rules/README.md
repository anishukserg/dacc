# dacc-rules

The single verdict code for [DACC](https://github.com/anishukserg/dacc) rules about the
shape of the source tree. A procedure macro and the gate both call it, so the two can
never disagree.

- **`Measure`** — what a rule measures: production lines per file, `mod.rs` files,
  part files, inline test modules, `pub mod` count, and a forbidden token pattern
  (`ForbiddenPattern { pattern, scope, production_only }`: matched on lexer tokens, never in
  comments and, outside an atom, never in strings, in files selected by path globs, with known debt as a count per
  file; the pattern is one or more alternatives separated by `|`, so `.unwrap( | .expect(`
  is two alternatives; there are no groups, a bare `|` always separates, an empty or a
  repeated alternative is refused, the longest alternative wins at a position and
  occurrences never overlap; the code sign `|` is written `\|`, in a `rule!` record as a raw
  string, `pattern: r"a \|\| b"`, which looks for the code `a || b`; the ratchet charges for
  a dropped alternative and for an added one that contains an old one or overlaps it with
  its end and start; a string in quotes inside the pattern is an atom that matches the value
  of a string literal, plain or raw, and a literal outside an atom matches nothing: `"text"`
  is the exact value, `"text"*` a value starting with the text (the star right after the
  closing quote), `i"text"` ignores the case of ASCII letters (the `i` right before the
  opening quote), `i"text"*` both; `r"text"` and `r#"text"#` are the same atom, `"a|b"` is
  one atom and not two alternatives, with a space it is something else (`"a" *` is an atom
  and the code sign `*`, `i "a"` an identifier and an atom); the value is compared after the
  escapes are expanded as the compiler sees them, on both sides, so `"a\tb"` equals a string
  with a real tab and `r"a\tb"` does not; byte strings, C strings, characters and numbers
  have no value and are still refused in a pattern; an atom compares with the whole value or
  with its start, there is no search inside a string; in a `rule!` record the quotes are
  written in a raw string, `pattern: r#"( "ANGARABASE_"* | , "ANGARABASE_"*"#`, which looks
  for a call argument that is a literal starting with `ANGARABASE_`; the ratchet lets a
  prefix replace the exact value and a case-insensitive atom replace a case-sensitive one,
  and charges for the reverse; a gap `..N` between two parts of an alternative skips from 0 to
  N tokens of any kind, `load ( ) ..12 . ok ( )` finds a call and an `.ok()` in the same
  statement and `assert ! ( ..32 . is_ok ( ) ) ;` a bare boolean assertion: N is written right
  after two dots with plain digits, from 1 to 64, the skipped tokens hold no `;` and are
  balanced in `( )`, `[ ]` and `{ }`, so a gap never leaves the group it began in, the shortest
  occurrence counts, a gap stands only between two parts and at most four to an alternative,
  and the ratchet charges for any change of a gap, because a longer gap catches no less but
  takes the position of the old occurrence), and a marker near a pattern (`MarkerNear { pattern, marker, window,
  scope, production_only }`: every occurrence of the pattern needs a comment holding the
  marker text within `window` lines before or after it; a marker in a string or an
  attribute does not count; known debt is the count of unmarked occurrences per file), and
  a required inner attribute in the crate root (`RequiredAttr { attr }`: the root file
  carries the attribute token for token, so a lint that the compiler or clippy judges stays
  switched on; no scope, no subsumption between attributes; known debt is 1 per root), a
  pinned inventory of occurrences (`PatternInventory { pattern, scope, production_only,
  mode }`: the occurrences of the pattern in each file are compared with a pinned count,
  `exact` requires equality both ways and `ratchet-down` only forbids growth; the pins
  are not debt, they have no executor and are not counted in `debt_capacity`), and a graph
  measure
  (`LintsInherited`: every member of the workspace snapshot has `lints=workspace`; it has no
  parameters and no scope, `is_graph()` is true, `check_crate` skips it because a crate sees
  only itself, and the registry scan judges it from `workspace.tsv` as a `const` assertion;
  known debt is the manifest of a member with the measure 1), and a banned dependency edge
  (`BannedEdges { from, to, kinds, reason }`: the edge from member `from` to member `to` is
  forbidden in the listed kinds, an empty list is every kind; the reason is required; another
  graph measure, judged by the registry scan, with no known debt), and an acyclic member graph
  (`Acyclic { kinds }`: the graph of the workspace members over the dependencies of the listed
  kinds has no cycle, an empty list is every kind; a graph measure too, with no known debt),
  and build scripts only for named members (`BuildScripts { allowed }`: a member of the snapshot
  with `build=yes` must be named in `allowed`, a named member without a build script is a stale
  permission; an empty list allows none; the list is the permission, so no known debt), and the size of a file
  in bytes (`FileBytes { limit }`: the whole file as it lies on disk, comments and test
  code included; known debt is the size in bytes), and numbered part files
  (`NoNumberedParts`: a file named `part_<digits>.rs` is a violation, known debt is 1 per file;
  `NoPartFiles` judges `part_<letter>.rs`, and the two stay apart; the measure has no
  parameters, a directory where numbered parts are allowed, such as `*_mutation_hardening_tests/`,
  is an exclusion of the rule's `scope`: `["**", "!**/*_mutation_hardening_tests/**"]`). It is
  `Copy` and can be built in a `const` context; the parsed form of a projection is `MeasureBuf`, and
  `MeasureBuf::loosened_by` names what a change of a parameter loosens.
- **`Rule`** — a measure, its reach and its test paths: `members` limits the rule to workspace members by
  package name patterns (`*` is any substring, `?` is exactly one character, a leading `!` excludes, the
  exclusion wins and the order does not matter, at least one include is required, a name without signs
  means what it always meant; empty is every member; the scan of the registry judges each element
  against the workspace snapshot and refuses an element that selects no member, an exclusion that removes
  none and a list that leaves no member, `members_fault`), `scope` selects files for a measure that has no
  scope of its own (`FileLines`, `FileBytes`, `NoModRs`, `NoPartFiles`, `NoNumberedParts`,
  `TestLocality`; empty is every file), `tests` adds path globs the rule counts as test files
  besides the built-in ones (a `tests/` directory, `tests.rs`, `*_tests.rs`), for a project
  that names them otherwise (`tests_*.rs`, `test_*.rs`, `*_tests/`). The fields are in the
  rule, not in the measure, so a record without them stays as it was. Every rule judges
  independently: a file under two rules must satisfy both, and each rule classifies test
  files by its own `tests`. Only a measure that tells tests apart takes `tests`
  (`FileLines`, `TestLocality`, and the pattern measures with `production_only`); any other
  measure refuses it, and so does an exclusion `!`. A reach is where the rule applies, so
  narrowing it is the loosening (`Rule::loosened_by`: `members narrowed`, `members changed` for a
  rewritten pattern, `scope narrowed`; members and scope are compared by text, the way the scope
  of a measure is); widening it is free. More test files means less production code judged, so an added
  `tests` glob is the loosening (`tests widened`, a rewritten one `tests changed`) and
  removing one is free.
- **`production_lines`** — an own lexer: strings, raw strings, characters and nested
  comments are skipped correctly, and items under `#[cfg(test)]` are not counted.
- **`parse_rules` / `parse_allow`** — the `dacc.rules` and `dacc.allow` projections.
- **`check_crate` / `check_member`** — walks the directory of the crate root file (`src/`, or the crate directory itself for a root like `lib.rs`) and the other cargo targets of the crate (its `tests/`, `benches/` and `examples/` directories and the file `build.rs`, at the default paths), applies the rules, and
  compares every violation with the allow list by a strict two-way ratchet. `check_member`
  knows the package name of the crate, so it judges the rules limited to `members`;
  `check_crate` does not, and refuses such a rule instead of guessing.

The crate has no dependencies and no unsafe code.
