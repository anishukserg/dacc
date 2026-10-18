# Moving a project from DACC 0.5.2 to 1.0.0

Rehearsed twice on clones of the nerpa pilot, with the DACC tree standing in for
1.0.0: first at 3d55075 from the commit where nerpa stood on 0.5.2 (602389b),
then, after the defects of that run were fixed, at cb54f4b from its real 0.6.0
state (53f90ab), following only what `cargo dacc upgrade 0.5.2 1.0.0` prints and
this page. The second run ended with nerpa's own gate green, the bootstrap
landing done, and two works landed with `work done` after it. The AngaraERP
pilot was read, not migrated: the "before" of the lint script, the obligations
list and the instruction mirrors comes from it, and says so.

The command output is the source of truth, this page is the route through it.
The records behind it are `doc/upgrade/u-*.rs`; when a step here disagrees with
`cargo dacc upgrade`, the output wins and this page is wrong.

## 0. Get the steps

```
cargo dacc upgrade 0.5.2 1.0.0
```

prints every step between the releases, grouped by release (records for the
coming release are labelled 1.0.0). Work through the lines in the order below,
not in the order printed.

## 1. Order of work

1. Toolchain. `rust-toolchain.toml` channel and the workspace `rust-version` to
   1.99.0. The newer clippy brings its own findings under `pedantic`; nerpa met
   `assert_is_empty` in six places (`assert!(x.is_empty())` becomes
   `assert_eq!(x, Vec::<String>::new())`, `assert!(!x.is_empty())` becomes
   `assert_ne!(x.len(), 0)`).
2. Pin the six `dacc-*` crates to the new version in one place of the
   workspace manifest, with `dacc-rules` and `dacc-rules-macro` if rules are
   used. The tool is installed at the same version (`tool-version-drift`).
3. Records of the registry: `tests: nonempty![..]` inside
   `Enforced::Adversarial` (66 files in nerpa, one regular expression);
   `loosen:` in every `admission!` (false for now); `introduces_norm: false`
   in every `adr!` and `rfc!` when the project is still on 0.5.2; for every
   `review!` the work and the reader, and the findings as `Finding` values
   (13 files; the old text does not say which work a reading belongs to, who
   held the profile or whether a finding is open, so these are judgements:
   nerpa mapped the twelve old readings to the work that introduced the review
   type, the thirteenth to its own work, readers to `Reviewer::Outside`, and
   old findings to `Resolved` with a note that the state was not tracked), and
   `reviewed: Reviewed::Unbound` for each of them: an old reading names no
   commit, so it counts for no new landing (a new review names the commit it
   read, `reviewed: Reviewed::Commit(CommitSha::new("<sha>"))`).
4. `doc/build.rs` becomes `emit_registry` plus `emit_markup`, and `doc/lib.rs`
   includes the generated files; this is where the registry meets the norms a
   hand-made build script could skip (section 4).
5. Replacements of the pilots' own machinery (section 2).
6. `cargo dacc emit workspace`, `emit rules`, `emit all`; commit what they
   write, including the `dacc.allow` of every member (nerpa forgot the one of
   `xtask/`; the commit tier passed, the full tier answered `rules-stale`).
7. `dacc.toml`: `wip_limit` is now `verification_capacity` (the tool refuses to
   start otherwise, and the refusal names the new key), an explicit
   `doctest_floor` is an exact count, `admission_approved_through`
   (section 3).
8. The ritual of section 3, then the gate: `cargo dacc gate --full` and the
   project's own command.

## 2. The replacements

### xtask lint → `rule!` (AngaraERP, read; mechanism checked in the nerpa clone)

Before, `xtask/src/main.rs` of AngaraERP, run by `gate_command = "cargo xtask lint"`:

```rust
const MAX_LINES: usize = 500;
...
    if name == "mod.rs" {
        problems.push(format!("{}: модуль через mod.rs запрещён (foo.rs + foo/)", path.display()));
    }
    let lines = text.lines().count();
    if lines > MAX_LINES { problems.push(format!("{}: {lines} строк — больше предела {MAX_LINES}", path.display())); }
```

After: two records, a component per member, a macro call per crate root.

```rust
// doc/rule/r-file-size.rs
dacc_work::rule!("r-file-size",
    origin: crate::adr::adr_2026_018,
    measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 },
    known: &[],
);
// doc/rule/r-no-mod-rs.rs: measure: dacc_rules::Measure::NoModRs
// crates/x/src/lib.rs, after the //! block:
dacc_rules_macro::check_crate!();
// doc/component/c-x.rs:  rules: RulesEntry::Macro,
```

Checked in a nerpa clone with `r-no-mod-rs` (a throwaway branch, not part of the
migration): the `cargo dacc emit rules` output is a line
`r-no-mod-rs	no-mod-rs` in `dacc.rules`; a stray
`crates/nerpa-proto/src/zz/mod.rs` turns `cargo dacc status` into
`nerpa-proto: 1 violation` and the build of the crate into
`r-no-mod-rs: mod.rs file — fix the violation or record known debt`.
The crate needs `dacc-rules-macro`, the registry crate needs `dacc-rules`.
Then the script loses the two checks, and `gate_command` goes when nothing is
left in it.

What `rule!` does not replace: nerpa's `xtask/src/lint.rs` has six rules
(an unwinding panic profile, impersonal module prose, missing module docs,
bare `unwrap`, `unwrap_or_default`, a changelog entry beside a corpus change).
None is a tree-shape measure, so none moved; every nerpa member is
`RulesEntry::Exempt` with that reason. The measures are `FileLines`,
`NoModRs`, `NoPartFiles`, `TestLocality`, `PubModCount`. The unit is lines,
the limit one number for all members; AngaraERP's `declare_baseline!` over the
bytes of registry documents (6000) has no exact equivalent.

### instruction mirrors → `emit all` (AngaraERP, read; nerpa, run)

Before: `.cursor/rules/ops-dacc.mdc` (70 lines) is a hand copy of the command
table, the ritual and the pinned install line; `AGENT.md` (78), `CLAUDE.md`
(77) and `QWEN.md` (8) import or index it. After: one generated file.

```
cargo dacc emit all        # writes AGENTS.md only
cargo dacc emit all --check
```

nerpa's `AGENTS.md` regenerated across the move gained the lines about
`cargo dacc status`, the Defect origin, `--origin request --intake`, and
`--red-before` for Defect. That is the drift a hand copy would have missed.
Delete the copied table, keep the project's own rules in the project's files,
and leave a one-line file for a tool that reads only its own name. `emit all`
does not write `CLAUDE.md`, `QWEN.md` or `AGENT.md`.

### proposal and tables → `intake!` (nerpa)

Before: a local `proposal!` type with `#[path]` modules, and two Markdown
tables, `docs/WATCHLIST.md` (32 rows) and `docs/OPEN_QUESTIONS.md` (5):

```
| W-001 | One-shot commands — `ansible all -a uptime` — are marked not scheduled | The roadmap already concedes ... | 2026-09-05 |
```

```rust
crate::proposal!(title: ..., status: ProposalStatus::Accepted, body: include_str!("../../docs/rfcs/0001-....md"),
    decided: &[crate::adr::adr_2026_0006, ...], specification: crate::rfc::rfc_2026_003, ...);
```

After: one file per item, 40 records and 27 text files in `doc/intake`.

```rust
dacc_work::intake!("i-w-001",
    title: NonEmptyStr::new("One-shot commands — `ansible all -a uptime` — are marked not scheduled"),
    kind: IntakeKind::Observation,
    source: NonEmptyStr::new("docs/WATCHLIST.md, W-001"),
    owner: crate::admission::a_maintainer,
    opened: dacc_core::date!(2026, 9, 5),
    due: dacc_core::date!(2026, 12, 31),
    outcome: IntakeOutcome::Open,
    text: include_str!("i-w-001.md"),   // the "why it might matter" column
);
```

A proposal is `kind: IntakeKind::Proposal` with `text: include_str!` on the
long-form file; an accepted one is `IntakeOutcome::DecidedBy(crate::adr::...)`.
The due date is mandatory, and an Open intake past it is refused by the gate
(`intake-expired`): an observation that "commits the project to nothing" now
commits it to a date.

### hand-kept obligations → `obligation!` (nerpa MAP.md; AngaraERP list, read)

Before, nerpa `docs/MAP.md`, the column "Held by" with a dash, and the
sentence "the dashes ... are the list of gates worth building next":

```
| A stage's exit criterion is met | `ROADMAP.md`, `CHANGELOG.md` | — |
```

AngaraERP's `docs/obligations.md` states the same thing as a temporary form
("the mechanism does not replace the list: a norm without an executor has no
landed work by definition") and keeps O-1 ... O-13 as a table
(`| O-4 | adr-2026-014 | the differential oracle ... | no code, no work | first plan in IR |`).

After: a record and a planned work. Since 0.6.0 a *planned* work discharges an
obligation; only a dropped one stops counting. So the norm without an executor
is exactly the pair (the registry does not compile with an obligation and no
work):

```rust
dacc_work::obligation!("o-exit-criterion-moves-roadmap",
    title: NonEmptyStr::new("A stage's exit criterion is met: ROADMAP.md and CHANGELOG.md change in the same commit"),
    discharge: Discharge::ByObligation,
    criteria: nonempty![NonEmptyStr::new("The gate refuses a commit that closes a stage and leaves ROADMAP.md or CHANGELOG.md out.")],
);
dacc_work::work!("w-gate-exit-criterion-moves-roadmap",
    slice: crate::slice::s_held_by_nobody,
    origin: WorkOrigin::Obligation(crate::obligation::o_exit_criterion_moves_roadmap),
    taxon: taxon!(Subsystem, Gate), radius: BlastRadius::Crate, ...);
```

The map's "Held by" cell names the obligation; the directory `doc/obligation`
is the list. Two obligations and one slice replaced the two dashes; AngaraERP's
thirteen rows were not converted (each needs a work and a slice it has not
planned).

### a second subject checker → commit rules (nerpa)

Before: `xtask/src/commit.rs`, 562 lines, a closed list of eight types, a
typo table, a 72/90 length pair, the shape `[TYPE] scope: subject`. dacc's
shape is `[TYPE](scope): summary`; the two did not even agree. After:

```toml
# dacc.toml, already there at 0.5.2
commit_types = "FEAT FIX PERF CHANGE DOCS TEST CI CHORE ADR PLAN"
subject_limit = "90"
commit_rules = "docs/COMMITS.md"
```

and `.githooks/commit-msg` is `exec cargo dacc hook commit-msg "$1"`. The
checker shrank to 121 lines, because `INV-PILOT-003` names the basis check and
its tests as its anchors and says the rule runs twice on purpose; an anchor
that lives in a duplicate must be moved or the invariant revised before the
duplicate is deleted. dacc has one length limit, not a comfortable and a hard
one.

## 3. The ritual and the bootstrap landing

`work done` replaces `commit` + `work land` (one commit, one run of the full
gate, journal in the same commit). Set the executor with
`git config dacc.executor <profile>` (`DACC_EXECUTOR` overrides it); the profile
is a record in `doc/admission/`, and its rights are read from the tree of the
PARENT of the landed commit. Declare the slice (by hand) and the works
(`cargo dacc work new <w> --slice <s> --origin toil --justification <text>
--taxon <subsystem of the project> --radius local --title <text> --outcome
<text>`) in a commit of their own first.

Order that worked on nerpa (0.6.0 state, one admission profile with landing and
no loosen, its journal naming a later commit than the grant as the landing):

1. A plan commit: the slice and three works (the move, the bootstrap, and the
   removal of the second commit checker).
2. The content of the move in plain `cargo dacc commit`s, with `loosen: false`
   in the admission record. The tree must already compile on 0.7 when the
   bootstrap is landed, because its candidate tree is the parent plus its two
   paths.
3. The bootstrap landing, exactly as the `admission_approved_through` step
   prints it: `admission_approved_through = "<start commit>"` in `dacc.toml`,
   `loosen: true` in the maintainer record, and
   `DACC_EXECUTOR=a-maintainer cargo dacc work done <w> -m "<subject in the
   form of commit_types: initial approval of admission rights>" --trailer
   "Dacc-Loosen: initial approval of rights at the upgrade" -- dacc.toml
   doc/admission/a-maintainer.rs`.
   The result: `work <w> is landed by this commit (commit = self)`, and in
   `doc/journal.toml` the `gate` and the `landed` events of that work carry
   `executor = "a-maintainer"` and `bootstrap = "true"`. It is the only landing
   with the mark; the landings after it have none.
4. Real works with `work done` after it. A work whose own commits were made
   before the bootstrap cannot be landed later by `work land` of those
   commits (`unlanded-grant`: the rights are read from the parent of the landed
   commit, which does not hold the boundary yet): give it a last commit and land
   that with `work done`. nerpa landed the removal of the checker that way, and
   the move itself with a changelog entry.

## 4. What the scan now refuses

Costs of moving a hand-made `build.rs` to `emit_registry`, all met by nerpa:

* the series of decision numbers must be contiguous (0048 then 050: a deprecated
  record 049 holds the number);
* a Toil work declares a radius no higher than Local (sixteen old works lowered,
  seventeen on the 0.6.0 tree);
* `#[path]` in the registry crate is refused;
* one `#[doc_anchor]` per item (three anchored functions of the old build script
  became three small functions);
* every registry directory must exist (`obligation`, `upgrade`, `guarantee`,
  `level`, `admission`), a placeholder file keeps an empty one in the tree.

## 5. Result of the rehearsal

On the clone: `cargo xtask ci` green (fmt, clippy, tests with and without
contracts, 72 invariants enforced, docs, deny, `emit all --check`), and
`cargo dacc gate --full` green; the step not run is `external names`, which
the pilot does not configure. About 1100 lines added and 1000 removed, most of
it the two mechanical edits of the 72 and 66 records.

## 6. Known gaps

Open in the tool, to be worked around until fixed:

* `cargo dacc ls`, `show` and `refs` do not know intakes, components or rules;
  read `doc/intake`, `doc/component` and `doc/rule` with ripgrep.
* Closed in 1.1 (decision 69, `u-1-1-0-intake-outcomes`): `IntakeOutcome` had
  `Open`, `BecameWork`, `DecidedBy` and `Rejected`; there was no outcome for
  "answered by an invariant" or "resolved otherwise", so answered questions and
  closed observations became `Rejected { reason }` with the old text. 1.1 adds
  `Answered { by: KnowledgeRef }` (a decision, a specification or an invariant,
  as a typed reference): replace such a `Rejected` with `Answered`. A proposal
  that settled eleven decisions still names one, because `by` is a single
  reference.
* Closed in 1.1 (decision 69): an observation has to carry a due date, and an
  Open one expires; a watchlist entry that promises nothing had no honest way
  to end. 1.1 adds `Noted { reason }`, valid only for an Observation (any other
  kind does not compile): it closes the observation without a placeholder work.
  The due date stays mandatory for every kind, and an Open intake past it is
  still refused by the gate; `Answered` and `Noted` are closed outcomes and
  never expire.
* `rule!` measures lines and has one limit for every member; a per-directory
  limit or a size in bytes cannot be expressed.
