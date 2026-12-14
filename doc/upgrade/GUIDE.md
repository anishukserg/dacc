# Moving a project from DACC 0.6.0 to 1.1.0

Rehearsed twice on clones of pilot B, from the commit where it stood on
0.6.0 (75f6e9b), with the DACC tree standing in for the unpublished 1.1.0 (a
`[patch.crates-io]` over the DACC crates, one line of scaffolding that is not
part of the move). The first run found what the tool did not say: the steps of
the move were not shipped with it, the norm of the Toil radius asked for 48
landed works to be rewritten, a work could be declared in a closed slice and
broke the build unseen, and several refusals named the wrong next step. DACC
fixed those (646b36c). The second run, at that commit, followed only what
`cargo dacc upgrade` prints and the draft of this page. It ended with pilot B's
own gate green in both tiers, the bootstrap landing done and the move landed
with `work done`, in six commits (section 9).

The command output is the source of truth, this page is the route through it.
The records behind it ship with the tool (`cargo dacc show <id>`); the project
needs no `doc/upgrade/` of its own for them. When a step here disagrees with
`cargo dacc upgrade`, the output wins and this page is wrong.

One part of this page is not covered by either rehearsal: the state of a
limitation record. Both rehearsals ran on the interim form where an accepted
limitation was written `accepted: Some(NonEmptyStr::new("..."))`; the release
you are moving to carries decision 78 (adr-2026-078): a limitation has a
status — `status: LimitationStatus::Live`, `Accepted(reason)` or
`Resolved(work)` — and the required step u-1-1-0-limitation-status asks a
project whose live limitations have a landed declaring work and none in flight
to mark them `Resolved`. The build now judges the status against the journal and names the
record it refuses: a `Live` limitation with a landed declaring Divergence work
and none planned or started; a `Resolved(work)` whose work has not landed, was
abandoned, or is neither a Divergence work naming the limitation nor a Defect;
and a `Resolved(work)` while a declaring Divergence work is planned or started.
A work that landed before the journal began has no events and counts as
planned, so its stale `Live` record builds silently and marking it `Resolved`
is refused: record the landing first with
`cargo dacc journal import --work <basis> --land <work>`. A Defect names no
limitation, so the build does not check that a landed Defect belongs to the
record. Accepting and
resolving were not exercised on the pilot B clones, and the numbers of section 9
do not cover them. The re-rehearsal on the shipped form
is tracked as the work w-guide-rehearsal (the limitation
l-guide-rehearsal-pre-d1) and runs after this release.

## 0. Before anything

1. Install the tool at the version the tree will pin:
   `cargo install --locked dacc-cli --version 1.1.0` (the binary is
   `cargo-dacc`, called as `cargo dacc`). Keep it first in `PATH`: an older
   `cargo-dacc` ahead of it answers `unknown command` to the new commands.
2. `cargo dacc --version` prints two lines, the tool and, in a tree that pins
   `dacc-work`, the pin and how it relates to the tool. On a tree still on
   0.6.0 the second line says `refused: ... the major versions differ`, and the
   exit code is 0. That is the expected state. The reading commands (`status`,
   `map`, `show`, `upgrade`) work; the ones that write or judge refuse with
   `tool-version-drift` and the advice to raise the pin (`emit`, `rules` and
   `gate` were tried; `commit` and `work done` do the same by their record)
   until the pin moves (section 2, step 2).
3. Disk. A gate run builds in `target/gate-tree*` of the repository besides the
   project's own target directory; pilot B took about 8 GB for the two. A full
   disk during a gate run fails it in ways that look like test failures.

## 1. Get the steps

```
cargo dacc upgrade
```

Run it in the tree before the pin moves. Without words it takes the pin of the
tree as the start and the tool as the end: `upgrade 0.6.0 -> 1.1.0: 28
required, 42 other`. The required steps come first with their `how`, cut to a
line; `cargo dacc show <id>` is the whole record (shipped ones too), `--full`
lifts the ceiling of 8 KB. After the pin has moved the same command says
`no upgrade steps`; ask for the range, `cargo dacc upgrade 0.6.0 1.1.0`.
`--registry` reads the project's own `doc/upgrade/` instead.

The 28 are 19 of 1.0.0 and 9 of 1.1.0. What each did to the pilot, so that a
project can tell which of them is its own:

* edits in the registry: `nonempty-enforcement` (66 invariants),
  `review-links` and `review-binds-tree` (14 reviews), `loosen-right` (2
  admission records), `emit-registry-entry` (`build.rs`, `lib.rs` and what the
  scan refuses, section 3), `msrv-1-99` and `msrv-1-99-1` (the toolchain);
* the ritual: `admission-approved-through` and `landing-executor` (section 4),
  `agents-md` (`cargo dacc emit all`);
* nothing, because the project has none of the thing: `api-surface`,
  `baseline-macro-removed`, `typed-discharge`, `rules-api`, `walk-all-targets`
  (no Rust against the dacc APIs, no rules), `snapshot-dep-kinds` (no
  `doc/workspace.tsv`), `gate-nextest` (the project sets `gate_command`),
  `history-evidence` (no `journal import`), `verification-capacity` (no
  `wip_limit` in `dacc.toml`), `attack-floor-exact` (`doctest_floor = "0"` is
  already exact), `record-form` (no `match` on a record enum);
* to know: `claim-time` (upgrade the tool in every worktree together),
  `inquiry-no-code`, `intake-record`, `defect-origin`, `land-independence`
  (a work above Local needs an independent review before it lands; the works
  below are Local).

`workspace-components` is a step of 1.0.0 that no longer asks for anything: the
snapshot `doc/workspace.tsv`, the `component!` records and the rule
projections belong to a project that keeps shape rules, and a project without
them keeps none (section 2, step 6).

## 2. Order of work

1. Toolchain. `channel = "1.99.1"` in `rust-toolchain.toml` and
   `rust-version = "1.99.1"` in the workspace manifest. CI follows
   `rust-toolchain.toml`. The gate's minimum-version tier runs on the
   workspace `rust-version`, so install that toolchain.
2. Pins. In the workspace manifest the `dacc-*` crates `"0.6.0"` become
   `"1.1.0"` (core, knowledge, work, scan, derive, journal; rules and
   rules-macro too, if used), then
   `cargo update -p dacc-core -p dacc-knowledge -p dacc-work -p dacc-scan -p dacc-derive -p dacc-journal`.
   `Cargo.lock` gains `dacc-rules` and `dacc-rules-macro`, which `dacc-work`
   now depends on. From here the tool commits and judges.
3. Records, by script. Three mechanical edits; the two scripts can be run again,
   the `sed` cannot.
   * `tests: &[..]` inside `Enforced::Adversarial { bypass, tests }` becomes
     `tests: nonempty![..]`, with `nonempty` added to the `use dacc_core::{..}`
     of the record. Only that `tests:`; the `tests:` of `invariant!` itself
     keeps `&[..]`.
   * `loosen: false,` after `irreversible:` in every `admission!` record (the
     right is granted in section 4, not here):
     `sed -i -E 's/^(\s+)irreversible: (true|false),$/&\n\1loosen: false,/' doc/admission/*.rs`
   * every `review!`: `work:`, `reviewer:`, `reviewed:` and the findings as
     `Finding` values. This is judgement, because the old text does not say
     which work a reading belongs to, who held the profile or whether a finding
     is still open. Pilot B mapped the ten oldest readings to the work that
     introduced the review type and the other four to their own works, the
     reader to `Reviewer::Outside { name }` with the first author, every
     finding to `Resolved` with the note that its state was not tracked, and
     every review to `reviewed: Reviewed::Unbound` (an old reading names no
     commit, so it counts for no new landing).

   The two scripts of pilot B are in section 8; they produce the same files on a
   second run unchanged.
4. `doc/build.rs` and `doc/lib.rs`. The scan is two calls, `emit_registry` and
   `emit_markup`; the rest of the script is what pilot B needs around them. This is
   pilot B's file as it was landed, less one comment that 1.1 made false (the
   strict lint profile of the registry crate is why the `allow` is there):

   ```rust
   //! Scans the registry through one call and writes the reference modules to `OUT_DIR`.
   //!
   //! The scan is `dacc_scan::emit_registry` (the entry of dacc 1.0.0): decisions,
   //! specifications, the plan and the journal fold. The markup of the code is
   //! `emit_markup`.
   //!
   //! A build script has one job and no fallback: if it cannot read the registry or
   //! write `OUT_DIR` it must stop loudly, so `unwrap` is the right tool here and a
   //! `cargo::` line is the only channel to cargo.
   //!
   //! The pilot's promises are held here as well (adr-2026-068): the reference
   //! constants, the journal fold and the radius ceiling are the sites the
   //! invariant records name, so the site marks carry their anchors.

   #![allow(
       clippy::unwrap_used,
       clippy::print_stdout,
       reason = "a build script reports and stops"
   )]

   use dacc_scan::ScanError;
   use std::{
       env,
       path::{Path, PathBuf},
   };

   /// The reference constants of the registry: a record that names a document
   /// that no longer exists does not compile (INV-PILOT-001).
   #[dacc_derive::doc_anchor(id = "a-reference-is-a-path-to-a-generated-constant")]
   fn decision_references(manifest: &Path, src_dirs: &[&Path], out: &Path) -> Result<(), ScanError> {
       dacc_scan::emit_registry(manifest, src_dirs, out)
   }

   /// The journal fold: a landing is refused without the gate proof recorded on
   /// the same tree (INV-PILOT-002). The fold is written by the scan; this holds
   /// that it was.
   #[dacc_derive::doc_anchor(id = "the-journal-fold-refuses-a-landing-without-its-gate")]
   fn journal_fold_written(out: &Path) {
       assert!(
           out.join("journal.rs").is_file(),
           "the scan wrote no journal fold"
       );
   }

   /// The radius ceiling, asserted over every work item (INV-PILOT-005). The
   /// assertion is written into the plan by the scan; this holds that it was.
   #[dacc_derive::doc_anchor(id = "the-radius-ceiling-is-asserted-over-every-work-item")]
   fn radius_ceiling_written(out: &Path) {
       let plan = std::fs::read_to_string(out.join("plan.rs")).unwrap();
       assert!(
           plan.contains("radius_within_slice"),
           "the scan wrote no radius ceiling into the plan"
       );
   }

   fn main() {
       let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
       let out = PathBuf::from(env::var("OUT_DIR").unwrap());
       let root = manifest.parent().unwrap();
       let (crates, xtask) = (root.join("crates"), root.join("xtask"));
       let src_dirs = [crates.as_path(), xtask.as_path(), manifest.as_path()];

       unwrap_scan(decision_references(&manifest, &src_dirs, &out));
       unwrap_scan(dacc_scan::anchors::emit_markup(&manifest, &src_dirs, &out));
       journal_fold_written(&out);
       radius_ceiling_written(&out);

       println!("cargo::rerun-if-changed=journal.toml");
       println!("cargo::rerun-if-changed=lib.rs");
       println!("cargo::rerun-if-changed=build.rs");
   }

   fn unwrap_scan<T>(r: Result<T, ScanError>) -> T {
       match r {
           Ok(v) => v,
           Err(e) => {
               println!("cargo::error=dacc: {e}");
               std::process::exit(1);
           }
       }
   }
   ```

   `emit_registry` declares the paths it reads for cargo itself. The third
   argument of both calls is the directories the markup is read from: `crates`,
   `xtask` and the registry crate. One `#[doc_anchor]` marks one item, so the three
   anchored functions of the old script (the reference constants, the journal
   fold, the radius ceiling: sites that invariant records name) stayed as three
   small functions, the call and two assertions that the scan wrote its files.
   `doc/lib.rs` replaces its five `include!` lines by the ten the scan writes:

   ```rust
   include!(concat!(env!("OUT_DIR"), "/adr.rs"));
   include!(concat!(env!("OUT_DIR"), "/anchors.rs"));    // was anchor.rs; crate::anchor is unchanged
   include!(concat!(env!("OUT_DIR"), "/governed.rs"));
   include!(concat!(env!("OUT_DIR"), "/rfc.rs"));
   include!(concat!(env!("OUT_DIR"), "/derived.rs"));
   include!(concat!(env!("OUT_DIR"), "/plan.rs"));
   include!(concat!(env!("OUT_DIR"), "/journal.rs"));
   include!(concat!(env!("OUT_DIR"), "/commit.rs"));
   include!(concat!(env!("OUT_DIR"), "/debt.rs"));
   include!(concat!(env!("OUT_DIR"), "/workspace.rs"));
   ```

5. The build loop. `cargo dacc run check -p <registry crate>`, then when it
   refuses `cargo dacc digest <log> --full`: the `run` answer cuts a long line,
   and the cut can fall inside the advice. Pilot B needed four turns; what the
   scan refuses, in the order it met it, is section 3. The scan stops at its
   first error (`#[path]`, then a prose link, one at a time); the contiguity of
   the decisions and the type errors of the records then come together, in one
   build.
6. Generated files. `cargo dacc emit all` writes `AGENTS.md` and says what it
   did not create: `doc/workspace.tsv` and `dacc.rules` ("the project has
   none"), `CHANGELOG.md` blocks ("no marked upgrade-notes block"). Leave them.
   Do not run `cargo dacc emit workspace` for the sake of
   `workspace-components`: once the
   snapshot exists, every member needs a `component!` record, or the registry
   does not build (`member pilot-b has no component! record`). The gate then
   marks the steps `workspace`, `rules projections`, `rules` and `changelog` as
   not run, which is right for a project without rules.
7. The gate. `cargo dacc gate --commit-tier`, then `cargo dacc gate --full`.
   Pilot B's came out `GATE OK (6 of 13, 7 not run; attacks 0)` and `GATE OK (7 of
   14, 7 not run)` with the project's own `gate_command = "cargo xtask ci"` in
   the middle of both. A project without a `gate_command` installs
   `cargo install --locked cargo-nextest` first; without it the gate refuses
   with `start-error` before `fmt` (from the step; pilot B sets one).
8. Plan the move. Executor first: `git config dacc.executor <profile>` (the
   profile is a record in `doc/admission/`). The slice is written by hand
   (`doc/slice/s-<slug>.rs`, a thrust of the project, `max_radius`); the work is
   not: all flags at once,

   ```
   cargo dacc work new w-dacc-110 --slice s-dacc-110 --origin toil \
     --justification "<why>" --taxon Pilot --radius local \
     --title "<title>" --outcome "<outcome>"
   ```

   `--taxon` is a subsystem of the project's `taxonomy.rs`; `--radius` is read
   in any case. Missing flags, origin flags included, come back as one list. The
   command writes `doc/work/<w-slug>.rs` and appends `doc/work-new.tsv`. Then
   the content and the plan in one `cargo dacc commit -F <file> -- <paths>`, the
   message ending in `Dacc-Work: w-dacc-110`. Name directories and files, never
   `target`; an untracked file is committed only if named (a directory names
   its untracked files). The commit runs no gate unless hooks are installed
   (section 5); in the rehearsal it took 1.6 s for 93 files.
9. The bootstrap landing and the landing of the move (section 4).

## 3. What the scan and the build refuse

In the order pilot B met them. The text is the tool's; the fix is what pilot B did.

* ``doc/proposal/mod.rs: `#[path]` imports code into the registry crate outside
  the scan``. The tool: remove the construct; where the file name equals the
  default path of the module, removing the attribute is enough, "but such a
  module stays outside the scan, and the tool does not see it". Pilot B removed
  the four attributes. The proposals remain a local type of the project, outside
  the scan; whether they become `intake!` records of kind `Proposal` is a decision
  of the project, not of the move.
* ``inline link: prose link `[grants]` references an anchor that is not marked
  with #[doc_anchor]``. The tool: if it is not a link (a TOML table name in a
  code span, for example), write the word without the brackets. Pilot B had two,
  `[grants]` and `[approval]` in `adr-2026-072`; look for the rest with
  `rg '\[[a-z_-]+\]' doc/adr doc/rfc`.
* ``dacc-scan: the adr-2026 series of ordinal numbers is not contiguous``
  (E0080; it names the series, not the number). Pilot B went from 0048 to 050. A
  record with status `Deprecated` fills the gap, and a project check of its own
  may ask the record to name a cost, as pilot B's `xtask docs` does: give it a
  `trade_offs` entry.
* ``mismatched types`` (E0308, 80 places): `tests: nonempty![..]`.
  `` missing fields `reviewed`, `reviewer` and `work` in initializer of `Review` ``
  (E0063, 14): the review script. `` missing field `loosen` in initializer of
  `Rights` `` (E0063, 2): the admission edit.

What the build did not refuse; the text of the step
`u-1-0-0-emit-registry-entry` as 1.1.0 prints it says the same
(`u-1-1-0-toil-landed-radius` and decision 75):

* A Toil work above Local that is landed no longer fails the build. Pilot B has
  48; none was touched. Do not lower the radius of landed works and do not give
  them another origin. A new Toil work above Local is refused, by `work new`
  before it writes (`toil-above-local`) and by the build.
* A missing registry directory is an empty kind, not an error (decision 75;
  `adr` alone is required). `obligation`, `upgrade`, `guarantee` and `level`
  need no `.keep` file.

## 4. The ritual and the bootstrap landing

`work done` replaces `commit` + `work land`: one commit, one run of the full
gate, the journal in the same commit. The executor comes from
`git config dacc.executor <profile>` (`DACC_EXECUTOR` overrides it). The rights
of the profile are read from the tree of the PARENT of the landed commit.

Since 1.0.0 a grant of rights counts only when a profile holding `loosen` has
landed it, and a project that never set `admission_approved_through` has no such
profile. Pilot B's history holds an old grant (`authorship` of `a-maintainer`,
commit 4a77530 of `w-dacc-060`) that nobody landed, so a landing is refused with
`unlanded-grant` until the boundary exists (observed with `work land`). After the plan commit, with the
executor set, `cargo dacc commit` prints the way out as its `next:` line
(`cargo dacc show u-1-0-0-admission-approved-through  # no boundary ... land
<w-slug> by the initial landing, which sets it`). Without the executor `next:`
still says `work land`, and that refuses with `landing-denied` and the line
`git config dacc.executor <profile>`: set it before the first commit.

The order that worked:

1. The content of the move and the plan, in plain `cargo dacc commit`s, with
   `loosen: false` in the admission records. The tree compiles on 1.1.0 and the
   gate is green on it (section 2).
2. A plan commit for the bootstrap: `cargo dacc work new w-admission-bootstrap
   --slice <the slice of the move> --origin toil ...`, committed with
   `Dacc-Work: w-admission-bootstrap`. Its `next:` names the initial landing.
3. The bootstrap, by the owner. In `dacc.toml`
   `admission_approved_through = "<git rev-parse HEAD>"`; in the record of the
   maintainer profile `loosen: true`. Then, one command:

   ```
   DACC_EXECUTOR=<maintainer> cargo dacc work done w-admission-bootstrap \
     -m "[CHORE](pilot): initial approval of admission rights" \
     --trailer "Dacc-Loosen: initial approval of rights at the upgrade" \
     -- dacc.toml doc/admission/<maintainer>.rs
   ```

   The result: `work w-admission-bootstrap is landed by this commit (commit =
   self)`, and the `gate` and `landed` events in `doc/journal.toml` carry
   `executor` and `bootstrap = "true"`; it is the only landing with that mark.
   The candidate tree of this landing is the parent plus those two paths, so the
   rest must already be committed. Possible only if no commit of the history ever
   had the key in `dacc.toml`; once it exists, removing it reopens nothing.
   Only the owner does this: the commit states who approves. The rehearsal ran it
   on a clone under the profile of the human maintainer.
4. The move itself, landed with `work done` and a content change of its own. The
   commit of step 1 precedes the bootstrap, and `cargo dacc work land <w> --commit
   <it>` reads the rights from the parent of that commit, where the boundary does
   not exist: `unlanded-grant`, whose printed advice still says to do the initial
   landing, which is done. Ignore it. Give the work one more commit, the one it
   owes anyway (pilot B: the changelog entry), and land that:
   `cargo dacc work done w-dacc-110 -F <message> -- CHANGELOG.md`. The slice
   closes when its last work lands (`slice s-dacc-110 is closed by this commit`).
5. `work done` without paths and without changed tracked files refuses with
   `no-paths-listed`, and now says what to do: list the paths after `--`, or, for
   a work whose commits are already made, `work land <w> --commit <sha>`.

A new work in a closed slice is refused before anything is written
(`work-in-closed-slice`: add a new slice record next to the closed one). `work
new` does not check that the slice it names has a record; a work against a
missing slice fails the build of the registry.

After this the rules are the usual ones: a boundary moved forward is a loosening
landed by a profile holding `loosen`; a boundary that names no commit is
`approved-through-unresolved`; a grant after the boundary that no holder landed is
`unlanded-grant`.

## 5. Hooks

At 0.6.0 pilot B has one hand-written hook, `.githooks/commit-msg`, which calls
`cargo dacc hook commit-msg "$1"`. No gate runs on a commit, and `cargo dacc
commit` took 1.6 s.

`cargo dacc hooks install` writes `commit-msg`, `pre-commit` and `pre-push` to
`.githooks/`, points `core.hooksPath` there, and writes the merge driver of the
journal (a line in `.gitattributes`, two keys in the local git config: every
clone repeats the command). On pilot B:

* without a flag it refuses, exit 1: `.githooks/commit-msg is not written by
  dacc — nothing is installed`. It is all or nothing and recognises its own file
  by a marker line, so a hand-written file is foreign even when it makes the same
  call. Nothing is damaged.
* with `--force` it replaces `commit-msg` by the standard text (the same call,
  without pilot B's comment), writes `pre-commit` and `pre-push` and
  `.gitattributes`. Commit the four files.
* to keep the hand-written file, add `.githooks/pre-commit` with
  `exec cargo dacc hook pre-commit` and `.githooks/pre-push` with
  `exec cargo dacc hook pre-push "$@"` yourself.

The cost is the point of the decision. With `pre-commit` every commit, `git commit`
too, runs the commit tier of the gate before it exists: pilot B sets
`gate_command`, so the tier is `cargo xtask ci` (the records tier is for projects
without one). 112 s in the rehearsal with a warm build. `--no-verify` skips it;
`pre-push` re-checks the landings in the journal of the pushed commits and runs
the dependency policy (read, not run in the rehearsal). Without the hook the gate
runs at landing and in CI only, which is where pilot B stands today. From 1.2.0
`pre-push` runs none of this: it only reads the verdicts of `cargo dacc push-check`
(`u-1-2-0-push-check`).

## 6. CI

Pilot B's job installs the tool from the pin: `sed -n 's/^dacc-core = "\([0-9.]*\)".*/\1/p'
Cargo.toml`, then `cargo install --locked dacc-cli --version "$DACC_VERSION"`. After
the move it reads `1.1.0` unchanged. In the second stage (section 7) the line
changes to `^dacc = `. `cargo dacc msg-check --range <base>..<tip>` over the
six commits of the move passed (`MSG-CHECK OK (6)`). The job names no toolchain,
so `rust-toolchain.toml` decides it.

From 1.2.0 DACC itself has no CI (decision 83): a runner is a choice of the project.
One that wants a server check calls the commands that judge a given range and keeps no
list of steps of its own: `cargo dacc gate --full`,
`cargo dacc msg-check --range <base>..<tip>` and
`cargo dacc gate --journal-only --base <base> --at <tip>`. `cargo dacc push-check`
is not for it: it works before a push, and after the push its range is empty.

## 7. The facade (optional second stage)

`u-1-1-0-registry-one-include`: the registry depends on `dacc` alone and the
`include!` list is one line. The old form builds as before; this is a choice. It
is a work of its own, in a new slice (the slice of the move is closed), and it
touched 405 files in pilot B, 400 of them records.

* `Cargo.toml`: `dacc = "1.1.0"` replaces core, knowledge, work, scan and journal;
  `dacc-derive` stays, product crates use it. `doc/Cargo.toml`: `dacc` and `chrono`
  under `dependencies` (`date!` expands to `chrono`), `dacc` under
  `build-dependencies`, no dev-dependency on `dacc-journal`.
* `doc/build.rs`: `dacc::emit_registry`, `dacc::emit_markup`, `dacc::ScanError`,
  `dacc::doc_anchor`. `doc/lib.rs`: the ten `include!`s become
  `include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs"));`
* the records and `lib.rs`:
  `find doc -name '*.rs' -print0 | xargs -0 sed -i -E 's/\bdacc_(core|work|knowledge|derive|journal)::/dacc::/g; s/\bdacc_scan::anchors::emit_markup/dacc::emit_markup/g; s/\bdacc_scan::/dacc::/g'`
* `.github/workflows/ci.yml`: the pattern of the `sed` line that reads the pin
  changes from `^dacc-core = ` to `^dacc = `.
* `Cargo.lock` is rewritten by the next build; `cargo update -p dacc` before it
  has the package says `did not match any packages`.

Then `work new` in the new slice, the plan commit, the edits, and
`cargo dacc work done <w> -F <message> -- Cargo.toml Cargo.lock doc .github`.
The gate was green in 51 s.

Decisions that stay with the project: `doc/proposal` (section 3), the hooks
(section 5) and whether to take this stage at all.

## 8. The scripts of pilot B

```python
#!/usr/bin/env python3
# invariants.py <repo>: tests: &[..] -> tests: nonempty![..] inside Enforced::Adversarial
import pathlib, re, sys
TESTS = re.compile(r'(Enforced::Adversarial\b(?:(?!\btests:).)*?\btests:\s*)&\[', re.S)
USE = re.compile(r'use dacc_core::\{([^}]*)\};')
for path in sorted(pathlib.Path(sys.argv[1]).glob('doc/invariant/*.rs')):
    text = path.read_text()
    new = TESTS.sub(r'\1nonempty![', text, count=1)
    if new == text:
        continue
    if 'use dacc_core::NonEmptyStr;' in new:
        new = new.replace('use dacc_core::NonEmptyStr;', 'use dacc_core::{NonEmptyStr, nonempty};', 1)
    elif USE.search(new):
        new = USE.sub(lambda m: 'use dacc_core::{%s, nonempty};' % m.group(1).strip().rstrip(','), new, count=1)
    else:
        new = 'use dacc_core::nonempty;\n' + new
    path.write_text(new)
```

```python
#!/usr/bin/env python3
# reviews.py <repo> <default-work> [v0011=w_other ...]: review! of 0.6.0 -> 1.0.0
import pathlib, re, sys
root, default, *pairs = sys.argv[1:]
override = dict(p.split('=', 1) for p in pairs)
NOTE = 'the state of findings was not tracked when this reading was written'
FINDINGS = re.compile(r'    findings: nonempty_str!\[\n(.*?)\n    \],\n', re.S)
for path in sorted(pathlib.Path(root).glob('doc/review/*.rs')):
    text = path.read_text()
    m = FINDINGS.search(text)
    if not m:
        continue
    items = [l.strip() for l in m.group(1).splitlines() if l.strip()]
    assert all(i.startswith('"') and i.endswith('",') for i in items), path   # one string per line
    reader = re.search(r'authors: nonempty_str!\[\s*"([^"]*)"', text).group(1)
    out = ['    findings: &[']
    for i in items:
        out += ['        Finding {', f'            text: NonEmptyStr::new({i[:-1]}),',
                '            state: FindingState::Resolved {', f'                note: NonEmptyStr::new("{NOTE}"),',
                '            },', '        },']
    out += ['    ],', f'    work: crate::work::{override.get(path.stem, default)},',
            '    reviewer: Reviewer::Outside {', f'        name: NonEmptyStr::new("{reader}"),', '    },',
            '    reviewed: Reviewed::Unbound,']
    text = text[:m.start()] + '\n'.join(out) + '\n' + text[m.end():]
    text = text.replace('use dacc_core::{NonEmptyStr, nonempty_str};\n',
        'use dacc_core::{NonEmptyStr, nonempty_str};\nuse dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};\n', 1)
    path.write_text(text)
```

For pilot B: `reviews.py . w_review_type v0011=w_pilot_measured v0012=w_pilot_verdict
v0013=w_independent_review_0013 v0014=w_invariants_second_read`. A new review
after the move names the commit it read:
`reviewed: Reviewed::Commit(CommitSha::new("<sha>"))`, and
`cargo dacc review snapshot <w-slug>` pins that tree for the reader. The move
itself is a Toil work of radius Local and needs no review. A branch that adds a
record in the 0.6.0 form while the move is under way is converted by the same
scripts after the merge; do the move on a quiet tree, the journal merges with the
driver of section 5.

## 9. Result of the rehearsal

On the clone, from 75f6e9b: six commits. Four for the move (the content and the
plan, the plan of the bootstrap, the bootstrap, the landing of the move) and two
for the facade (the plan and the landing). 97 files for the move (773 lines added,
325 removed), 405 for the facade, 409 in all. The gate, in the order it ran:
`--commit-tier` green on the first run (cold build, 8 min 49 s), `--full` green
(168 s), the bootstrap landing (236 s), the landing of the move (51 s), the
landing of the facade (51 s); every one `GATE OK`, 7 steps run and 7 not run
(external names, workspace, rules projections, rules, changelog, intake, levels:
nothing in the project asks for them). Not counted: the two full-gate runs that a
full shared disk killed, and the 112 s of the hooks experiment. The first
rehearsal needed 6 commits, 441 files, 39 minutes and 11 gate runs, because the
tool then asked for the workspace snapshot, thirteen component records and a
rewrite of 48 landed works, and about eight of its minutes went on refusals that
named the wrong step. This one took 44 minutes of wall time, about 15 of them
lost to the disk.

## 10. A project that comes from 1.0.0

`cargo dacc upgrade` in the tree prints `upgrade 1.0.0 -> 1.1.0: 9 required, 37
other` (not rehearsed; read from the tool). The nine: `gate-nextest` (install
`cargo-nextest` unless the project sets `gate_command`), `history-evidence`
(nothing unless `journal import` is used), `limitation-status` (mark the
limitations that landed work has fixed `Resolved`; the build judges `Resolved(w)`
against the journal fold, and a Defect target only by its landing; a work that
landed before the journal needs `cargo dacc journal import`), `msrv-1-99-1` (toolchain and
`rust-version` 1.99.1), `record-form` (a `_` arm in every `match` on a record enum
in code), `review-durable` (a review names a commit of the history: commit the
content, then `work done` without paths; a review snapshot cannot be landed),
`rules-api` and `walk-all-targets` (only a project with rules: run
`cargo dacc gate` or `cargo dacc rules` after the update, because benches,
examples and `build.rs` are now seen), `snapshot-dep-kinds` (only a project that
keeps `doc/workspace.tsv`: `cargo dacc emit workspace` and commit it, until then
the registry does not build with `StaleSnapshot`). Raise the pins and `cargo
update`; a tree pinned below 1.1 is refused by the tool. The records, the build
script and the ritual are already in the 1.0 form. A project that never landed
the bootstrap can still do it (section 4), as long as no commit of its history
has had `admission_approved_through` in `dacc.toml`. The facade of section 7 is
open to it as well.

## 11. Known gaps

What the tool of 1.1.0 says that can mislead on this move; each is a defect
of the tool, not of the page, and drops out of it when fixed.

* The advice of `unlanded-grant` for a commit made before the bootstrap names the
  initial landing after it has been done (section 4).
* `next:` after a commit names `work land` when no executor is set; the refusal
  that follows names `git config dacc.executor` (section 4).
* The contiguity error does not name the missing number.
* The refusal for a missing `check_crate!()` names `dacc::check_crate!()` and
  `RulesEntry::Exempt` as the other way; a project on the layer crates writes
  `dacc_rules_macro::check_crate!()` and needs `dacc-rules-macro` in the member.
* `work new` does not check that the slice has a record.
* Optional replacements of a project's own machinery (a lint script as a `rule!`,
  tables as `intake!` records, the hand-kept obligations, a second commit
  checker) were rehearsed on the move from 0.5.2 and not in this run; 1.1 closes
  what blocked them there (`cargo dacc ls`, `show` and `refs` read intakes,
  components and rules; `IntakeOutcome` has `Answered` and `Noted`; more measures,
  `u-1-1-0-rule-scope`). Read `cargo dacc upgrade --full` for them before
  starting any.
