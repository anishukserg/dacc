# DACC — a methodology for managing Rust mega-projects

**Full name:** *DACC — Architecture-Derived Delivery Methodology for Rust Mega-Projects*
**Russian name:** «Стапель» (slipway)
**Methodology version:** 1.5 (the normative text is moving into the registry; the markdown specification is removed; the methodology runs its own work by its own rules)
**Status:** a draft working standard; product-independent core
**Requirements:** Rust ≥ 1.99.1 for crate consumers (decision 58: the rule macro for product crates needs `proc_macro::Span::local_file`; the gate builds all targets and runs the attacks on 1.99.1); development is on stable with the exact version from `rust-toolchain.toml`, and the gate checks the error codes of the adversarial doctests under `RUSTC_BOOTSTRAP=1` (decision 12); git is required from L2, where the journal appears; the gate also needs `cargo-nextest` for its test step (decision 74) and `cargo-deny` for the dependency policy of its full tier (decision 13)

---

## What it is

> **Docs as Compiled Code** — not "documentation as code", but documentation that compiles. The difference is that the first gives it the process of code, and the second gives it the responsibility of code: it stops building when what it references disappears. The reference graph breaks, not the lie: a perfectly formatted wrong document will still build.

DACC is a methodology and a crate for projects where the binding constraint is not how fast code is written, but **holding the architectural integrity of a system that dozens of people and AI agents change at the same time**: databases, ERP platforms, systems software in Rust.

The difference from Scrum and related frameworks, in one phrase: Scrum models people and time, DACC models the system, its boundaries, and the capacity of its checking loop. The difference from a "toolbox" is that the rules are backed by a crate: requirements are not recommended, they are held by a mechanism. A large part is held by making a violation **unrepresentable** — the registries live in Rust, references between them are paths to constants, and interdependent fields are combined so that an inconsistent state cannot be written. The rest is a validator binary on a pair of "commit hook plus mandatory CI" (decisions 3 and 4 in the registry).

### The load-bearing theses

1. **Work derives from architecture, not from a backlog.** The graph: `RFC (what is required) → ADR (how it was decided) → WorkItem (who does it)`. A reference to a decision is a path to a constant generated from the registry, so work without an existing decision **does not compile**; the requirement that the decision also be active is checked on the way into the main branch.
2. **Reversibility is estimated, not complexity.** The single axis of risk is the cost of undoing a change. It also determines the strictness of the check and the agent's admission.
3. **Readiness has proof.** "Done" is not a person's opinion, but passing executable gates with an artifact on a specific commit.
4. **State is history, not a status.** An append-only journal of events in git; the current state is a fold. An audit of who did what and on what basis, including agents.
5. **Entry is limited by checking capacity, not by desire.** The scarce resource is not executor productivity, but the throughput of review and gates.
6. **Human and agent share one interface.** The only difference is the admission profile and which gates a human must close.
7. **The mandatory is minimal.** Everything that can be made an optional acceleration is made optional. Every hard requirement is one more way not to get off the ground: a methodology demanding ten conditions will not be adopted in a project where nine are satisfiable. A requirement becomes mandatory only if one of the invariants breaks without it.
8. **A rule is replaced by the form of the record.** A rule can be asked to be followed, it can be checked, or it can be arranged so that a violation cannot be typed. The first is held by memory, the second by the fact that the check was not turned off, the third has no switch at all. Wherever possible, the third is chosen: interdependent fields are combined into one variant, non-emptiness is expressed by a type, a reference becomes a path to a constant.

   The boundary of acceptance is named together with it: types catch **inconsistency** — a reference to nowhere, a forgotten case, contradictory parts of a record. They do not catch **what is wrong in substance**. A perfectly formatted bad decision will build.

---

## Three layers

| Layer | Answers | Key entities | Specification |
|---|---|---|---|
| **Knowledge**<br>*Docs as Compiled Code* | what is decided and why | ADR, RFC, glossary, invariants, code anchors, `Baseline`, taxonomy | RFC-0001 |
| **Work** | who, in what order, with what proofs | Thrust, Slice, WorkItem, `WorkOrigin`, `BlastRadius`, Gate, journal, incoming flow, debt ledger | RFC-0002 |
| **Access** | how a human and an agent read it | map, descriptors, reverse index, context packages, output schemas | RFC-0003 |

The knowledge and work layers **do not depend on each other** as libraries: the reference type is declared in the shared core, not in another layer. Resolving a reference to a concrete document happens at the level of product registries, where `build.rs` scans the decision registry and generates constants. This keeps the knowledge layer usable alone (level L1) and makes the transition gradual.

---

## The vertical slice

Work in DACC is organized in **vertical slices**, not horizontal layers: a layer answers one question, and a slice cuts through all layers at once — from a decision to code with proof.

- **Thrust** — an outcome for months, for which slices are cut.
- **Slice** — a vertical change for weeks, closed on the outcome, not the calendar.
- **WorkItem** — from half a day to a week.

A slice is vertical: it starts with a decision or specification in the knowledge layer, passes through work items in the work layer, and ends with a verifiable outcome. A slice is ready not when "all tasks are done", but when the outcome declared in the slice is achieved.

---

## Where things live

| Where | What | Status |
|---|---|---|
| [GUARANTEES.md](GUARANTEES.md) | **read first:** why this exists, what is chosen against what, what is guaranteed and how, what is not guaranteed | non-normative, for people |
| `DACC.md` (this file) | the foundations: purpose, theses, layers, invariants, levels | normative for the invariants |
| [doc](doc) | DACC's own documents as one crate (decision 11): decisions (ADR) and specifications (RFC); the work plan — thrusts, slices, work items | decisions and specifications are normative, the plan is working |
| `crates/dacc-*` | the methodology libraries — shared types, the knowledge layer, the work layer, the scan, the marker attribute — and the `cargo dacc` tool for commit rules, the gate and hooks (decision 14) | — |
| [examples](examples) | a demo registry and annotated code: the reference mechanism by example | — |

The eight-part markdown specification is removed (decision 9): the normative text moves into the registry in full (decision 6), and the markdown render is the first slice of that direction. Until the move is complete, the old text is kept in the local earlier history of the repository, which is not published.

---

## Five invariants that cannot be configured

Everything else — numbers, rhythm, roles, the gate catalog, the taxonomy — is configured by the product. Only these five are immutable:

0. **The mandatory has an executor.** Any new mandatory step requires a blocking check; "mandatory" without a mechanism is silently skipped. A norm with no executor is recorded as a norm without an executor — and goes into the plan instead of creating false confidence. This invariant applies to the methodology itself.
1. **Work has an origin.** `WorkOrigin` with a required reference to an active decision or specification. The one explicit exception is `Mandate` — an external order naming the authority and the date.
2. **Readiness has proof.** `Landed` requires the successful passing of every mandatory gate on the same tree.
3. **State has history.** The journal is append-only; there are no mutable status fields.
4. **Reversibility determines strictness.** The radius sets the mandatory gates, the required review independence and the agent's admission ceiling; lowering the radius is only through a proof of isolation.

---

## Conformance levels

A level is declared **per subsystem**, not per project: one can work at L3, another stays at L0. A level can only grow; lowering requires an ADR.

| | Mandatory | Gives |
|---|---|---|
| **L0** Observation | crates are wired in, introspection works | a project map, a baseline |
| **L1** Knowledge | taxonomy, owners, a per-subsystem `Baseline`, ADRs for new decisions | the agent gets constraints and invariants; the document graph is valid |
| **L2** Checking | a gate catalog, the journal, proofs on `Landed` | "done" stops being an opinion; an audit |
| **L3** Derivation | `WorkOrigin`, radii, a debt ledger with capacity, a TTL on the incoming flow | work without a decision is impossible; debt is bounded |
| **L4** Autonomy | agent profiles, verification capacity as a WIP limit, metrics | machine admission of agents; entry is bounded by capacity |

The normative core is levels L1 and L2; execution choreography, session coexistence, forecasting and metrics are extensions until a pilot needs them (decision 7).

---

## First touch

The commands below are the access-layer contract (RFC-0003), and they are implemented in `cargo dacc`: `map`, `where`, `ls`, `show`, `refs`, `find`, `brief`, `state`, `board`, `drift`, `conformance`, `survey`, `emit` and `help`. Beside them work the commit rules — `commit`, `msg-check`, `gate`, `hook`, `hooks install` (decision 14) — and the work journal — `work`, `slice`, `journal` (decision 15). The contract has been exercised only on DACC's own registry.

### For an agent

```bash
cargo dacc map --format json
```

Do not use `find`, `grep`, `ls` to look for decisions, specifications, terms, invariants, code anchors, tasks, debt or owners — all navigation goes through `cargo dacc`. `ripgrep` is allowed for text search over sources.

Before changing any file:

```bash
cargo dacc where --file <path> --format json
```

For a file that carries `#[doc_anchor]` markup the answer contains: the subsystems named by the documents that reference the place, the owners (the authors of those decisions), the decisions and specifications with their constraints, the invariants, the works related to the place, the gate list, and — directly — whether you are allowed to touch it under your admission. A file without markup gets one line saying so, not an empty success.

The directive is written to `AGENTS.md` by `cargo dacc emit all`, which also regenerates everything else the project generates and runs its `regen_command`. Its freshness is a step of the gate, so it is checked by the pre-commit hook and by CI; `cargo dacc emit all --check` makes the same comparison by hand, for the other generated files as well, and does not run `regen_command`. A tree without `AGENTS.md` skips the step, and the gate verdict names it as not run. The full CLI contract is `cargo dacc help --format json`.

### For a person opening the project for the first time

```bash
cargo dacc map                      # what is in the project
cargo dacc conformance              # decisions, works and declared level per subsystem
cargo dacc ls adr --status Active   # the active decisions
cargo dacc where --file <file>      # what is known about this place in the code
cargo dacc board                    # what is in flight right now
cargo dacc drift                    # annotated code that no document references
```

### For a person starting a project

A Rust project in a git repository, with at least one commit and a compiler not older than the `rust-version` of DACC, starts with one command:

```bash
cargo dacc init [--doc <directory>] [--dry-run] [--format json]
```

It makes a registry crate — on the facade `dacc` alone, pinned to the exact version of the tool (`=`, so that `cargo update` cannot raise it above the tool), with `chrono` for dates — a member of the workspace of the root `Cargo.toml`, and writes `dacc.toml` (the registry directory, an attack floor of 0 and the boundary of approved grants), `AGENTS.md`, drafts of the first decision, specification, thrust, slice and work, and the admission profile of the owner. The root manifest is edited line by line, without parsing TOML: one line of `members`, a multi-line `members`, a `[workspace]` section without `members`, a package manifest without the section, or no manifest at all (a virtual workspace). A form the edit does not recognize is a refusal that names the line to add by hand. Every refusal comes before the first write and leaves the tree as it was: not a git tree, `dacc.toml`, the registry directory or `AGENTS.md` already there, no `user.name` in git, no commit, a compiler below the minimum (the answer names the version and the file that pins it: `rust-toolchain.toml` or `rust-toolchain`). Running it twice is a refusal. `cargo update --workspace` then enters the registry dependencies in `Cargo.lock`, because the gate builds with `--locked`; if it fails, `init` says so and still succeeds.

```text
$ cargo dacc init
.
├── + AGENTS.md
├── + Cargo.lock
├── ~ Cargo.toml
├── + dacc.toml
└── doc
    ├── + Cargo.toml
    ├── admission/a-owner.rs, adr/adr-2026-001.rs, rfc/rfc-2026-001.rs,
    │   thrust/t-adopt-dacc.rs, slice/s-adopt-dacc.rs, work/w-adopt-dacc.rs
    └── + build.rs, lib.rs, taxonomy.rs
next, land the first work and then install the hooks:
  DACC_EXECUTOR=a-owner cargo dacc work done w-adopt-dacc -m '[CHORE](core): start the project registry' --trailer 'Dacc-Loosen: …' -- Cargo.toml Cargo.lock dacc.toml AGENTS.md doc
  cargo dacc hooks install
```

The first landing reads the rights of its own tree once: the project has no admission records yet, `dacc.toml` introduces the boundary `admission_approved_through`, and the profile `a-owner` (the name from `git config user.name`) holds every right (the bootstrap landing, decision 61). The command carries the trailer `Dacc-Loosen` for that grant. The landing runs the full gate tier, which needs `rust-version` in the root manifest and a `deny.toml`; `init` names what is missing and does not write it. After the landing run `cargo dacc hooks install`; from then on commits go through `cargo dacc commit`, and `git config dacc.executor a-owner` stops the `DACC_EXECUTOR=a-owner` prefix. A work of radius Crate or above needs an independent review by another profile, so the project adds the profiles of its reviewers to `doc/admission` before it plans such work.

A directory of the registry that has no records does not exist in a new project: a missing directory, `adr` apart, is an empty one. A registry without a single decision is refused, as before. The records `init` writes are drafts, and a draft with an empty meaning passes every check; the first of the honest boundaries below names that. A new project keeps its slices open: a slice closes when its specification has an `Enforced` `invariant!` record with a live `enforced_by` anchor and a `tests` anchor, and the draft has none. The registry does not call `dacc::check_crate!()` yet: the call needs `dacc.rules`, which `cargo dacc emit rules` writes once `cargo dacc emit workspace` has run and every member has a `component!` record.

### For a person adopting the methodology in an existing project

```bash
cargo dacc survey
```

The survey reads and counts and changes nothing in the project (given a path argument it writes the same plain-text report to that file). It reports the number of crates and Rust sources, the number of `#[doc_anchor]` markings, the `dacc-*` dependencies of each crate under `crates/`, the number of works and of registry records by kind, and a bus factor from the authors of the git history. It does **not** yet look at public APIs, test coverage or candidates for irreversible changes, and it proposes no taxonomy. It needs a git repository and an existing — possibly empty — `doc/work` directory; without one the command refuses with `plan-not-read`.

---

## Applicability threshold

The methodology pays off if **at least two** conditions hold (the defining one is not code-base size, but the presence of irreversible changes):

- there are changes of class `Persistent` or `Irreversible` — the data format on disk, a network protocol, migrations;
- ≥ 20 % of changes are made by AI agents;
- the cost of fixing an architectural error is an order of magnitude above the cost of preventing it;
- ≥ 15 crates or ≥ 3 teams with different ownership zones.

Below the threshold, the knowledge layer at L1 is enough. Applying full strictness to reversible work is a documented pathology of risk-graded processes, not caution.

---

## Honest boundaries

The methodology does not solve the following, and it says so directly rather than staying silent:

- **It does not make estimates precise** — it replaces an estimate with a probabilistic forecast from history, which requires accumulated data.
- **It does not guarantee the value of the outcome** — it checks measurability, not usefulness. Product research is not replaced.
- **It does not protect against formally correct but empty decisions** — an ADR written for the right to start work passes all checks. The drafts that `cargo dacc init` writes are of this kind: a new project has a decision, a specification, a thrust, a slice and a work that pass every check before anyone has rewritten them.
- **It does not give real-time state** — the journal in git lags by the time until `git pull`.
- **It does not prevent degradation through extending exceptions** — the auto-expiry of waivers makes silently disabling gates harder, but systematic extension bypasses the protection legally.
- **It does not remove the bottleneck on subsystem owners** — it makes it visible and bounds entry, but does not increase the number of people able to review the data format.
- **It is not adopted anywhere except DACC itself.** The mechanisms work on DACC's own registry and plan and on a demo example; they have not worked in any third-party project. Beyond that there were two checks: a four-party independent review of the specification, which found several non-existent guarantees, and an adversarial code check, which found six false promises, closed by attacking tests.
- **The pilot on its own project (pilot B) passed the knowledge layer.** Wave 3 moved 62 invariants and 3 RFCs to typed records with code anchors and recorded what the check catches and what it misses: compilation catches renames, deletions, duplicate IDs and wrong attribute placement; independent review found five semantic drifts that the compiler cannot catch — `decided` overriding "Touches", an incomplete `decided_by`, empty `related_rfcs`, narrowing `specification` to a wire, and four proptest tests behind one anchor.
- **Five mechanisms are hypotheses** until a check runs against its declared criteria: the drift index as a governing metric, the computed verification capacity, refusing to hand out work by admission, the debt ledger with capacity and a mandatory trigger, and the journal as the only carrier of work state. Each hypothesis must have a failure criterion declared before the check; those criteria are decision 52, and a prototype is not a check.
- **The auditor is the same as the audited.** The matrix "risk level determines mandatory verification" is borrowed from aviation and automotive standards, but there a certifying authority stands behind it. We have none, and that explains why risk marking can be understated, capacity overstated, and the gate self-test made formal. The ways of such hollowing-out are listed in [GUARANTEES.md](GUARANTEES.md).
- **Executor identity is not attested.** The "an agent did this" record in the journal is written by the executor itself. An agent working under a human's account is indistinguishable from a human, and all agent guarantees — "an agent is not a signatory", the requirement of different models, the admission check — do not fire on such an actor.
- **A limitation can be accepted with a reason, and the reason is not checked.** A `limitation!` record may carry the optional field `status` in the section after `;` — `status: LimitationStatus::Accepted(NonEmptyStr::new("…"))` ([decision 77](doc/adr/adr-2026-077.rs), the form of the field in [decision 78](doc/adr/adr-2026-078.rs)). Such a limitation needs no `Divergence` work and does not hold its slice open, so a boundary the project knowingly will not fix is named without a stub work; a reason together with a live `Divergence` work that names the same limitation does not build, because a record has one state, and the error names the limitation; a work that was dropped does not get in the way, so the path is: decide not to fix, drop the stub work, accept the limitation. Nothing checks that the reason is true or sensible, and an agent can write one: there is no right to accept, and the visibility is the only protection. `cargo dacc status` names the number of accepted limitations, and `cargo dacc ls limitation --status accepted` lists them with their reasons; the commands read the text of the field and do not evaluate it, so a status written any way but one of the three literal forms (a `const`, a condition) shows as `unreadable`, neither live nor accepted. The read is of text, so the registry build is the arbiter: for each record whose status the scan reads, it generates an assertion that the status class read from the text (live, accepted, resolved) equals the class of the value the compiler sees (`dacc_work::limitation_status_class`), so a record that shadows the type name in its own file (`mod LimitationStatus`), or any other divergence between the text and the value, is a build error naming the limitation (work `w-limitation-status-agreement`, closing the limitation `l-status-read-from-text`); a record whose status is not one of the three literal forms is not asserted and shows as `unreadable`. A limitation is lifted by `status: LimitationStatus::Resolved(crate::work::<w>)` naming a landed `Divergence` work with its slug (a `Defect` work is also accepted by the registry, but see below), and a `Divergence` work lands in the same commit as this record: `cargo dacc work done <w> -- <the record file>` is the only path, because the full gate of the landing judges the journal as it will be after the landing (work `w-divergence-landing`); an ordinary commit that marks a limitation `Resolved` by a work that has not landed is refused, so `work land` cannot lift a limitation, and a landing that leaves the record `Live` is refused by the full gate before the commit. Content that `regen_command` generates from (upgrade records, decisions) is committed beforehand with the limitation still `Live`: with `Resolved` and an unlanded work the registry does not build, and `regen_command` fails. The review of a `Divergence` work names the content commit, and the change of the status of the one record its origin names (`limitation: …`) at the landing does not make that review stale: the record must be `Live` in the reviewed commit and `Resolved` by this work in the landing commit, and the fields of the macro other than `status` must be equal (comments and elements of the file outside the fields are not compared); any other difference in the fields or the status, or in another record, does (`review-stale`). A `Defect` work gets nothing forgiven: it does not declare the limitation, `Live` after its landing is consistent, and `Resolved` goes in a separate commit after the landing.

The boundaries of each part of the specification move into the registry together with the part.

---

## Architectural balance

Independent review reduced the mechanics to a table of "strength → confirmed gap → status". A refinement the review did not make explicit: **a gap is not a synonym for a defect**. A gap is of three kinds — **real** (needs closing), **conscious compromise** (a boundary of the audience or the mechanics) and **invariant** (not a gap, but a fixed property).

```
            dacc (facade)   ←── macros expand the $crate of the source
           /     |     \
    dacc-work  dacc-knowledge  dacc-journal
           \     |     /
              dacc-core    (types, taxonomy, nonempty, radius)
             /          \
       dacc-scan      dacc-access
```

| Mechanism | Strength | Confirmed gap | Kind |
|---|---|---|---|
| Public facade `dacc` | one entry point for the consumer | was: macros expanded `$crate` of the source crate, so the consumer pulled the L1 crates — **closed** by `s-facade-single-dependency`: markup and macros reference the facade; and the code the scan generates named the layer crates directly, so a registry still needed them — **closed** by `w-registry-one-include` (decision 76): `dacc::emit_registry` and `dacc::emit_markup` name the layers through the facade, the registry depends on `dacc` and `chrono`, and its `lib.rs` is `dacc::check_crate!();` and one `include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs"));`; the sample `examples/frozen-facade` holds this form next to the old one | **real** — closed by that work |
| Toil channel | a light path for small edits without overhead | was: no structural radius limit — a "routine" edit could claim `Crate` and touch the public API — **closed** by `s-toil-radius`: a Toil work that is not landed yet (planned or started) cannot declare a radius above `Local`; a work landed, landed from history or abandoned is history and is not judged, because the norm came after it (`w-toil-landed-radius`) | **real** — closed 2026-09-29 |
| `Evidence` proof | point attestation of the tree (`content_hash` without the journal) | a commit reference degrades after aggressive git GC | **conscious** — a property of git |
| `BlastRadius` scale | risk control without path binding | does not physically limit diffs | **conscious** — an axis of reversibility, not a map of files |
| Registry `doc/` | an isolated leaf crate, zero impact on the product build | a typo in a macro requires reading Rust diagnostics | **conscious** — an audience compromise (engineers and agents) |
| `Obligation` lifecycle | "forgetting" an open question is unrepresentable — a gate check | strict discipline of closing by a landed work | **invariant** — not a gap |

The system does not try to be "convenient for everyone" — it consistently builds a provable development pipeline. The two real gaps found by the review — `$crate` in the facade and the radius limit of `Toil` — are closed by their slices (`s-facade-single-dependency`, `s-toil-radius`); what remains in the table are not defects, but declared boundaries.

---

## Version history

| Version | Date | Change |
|---|---|---|
| MRCD-RC 5.1 | 2026-09 | The knowledge layer as an independent standard: documentation as compilable Rust code, bidirectional code anchors |
| DACC 0.1 | 2026-09-09 | The work layer: origin of work, reversibility, gates, event journal, roles, rhythm, metrics |
| DACC 0.2 | 2026-09-10 | Full expansion of reversibility; incoming flow, debt ledger and research; verification-capacity limit; viability check against references |
| **DACC 1.0** | 2026-09-10 | Merged into one methodology: three layers, one validator, one `dacc-*` crate namespace. New: the access layer, per-subsystem conformance levels, `Baseline` records, the violation ratchet, separation of configurable and immutable, a migration path for an existing project |
| **DACC 1.1** | 2026-09-10 | Text revision. **Refuted and fixed:** the carrier of the work registry, agent rights (a single radius ceiling → three independent rights: authorship, landing, irreversible execution), the applicability threshold. **Added:** execution choreography with per-model independence and checkpoints; anti-vacuous proof kinds (`RedBefore`, `MutationProof`, `AntiVacuum`); model quotas in verification capacity; the `state` command to restore the picture after context compression; a ban on a shared mutable file; perpetual debt as a reclassification, not a ban |
| **DACC 1.2** | 2026-09-10 | Independent review in four pairs of eyes: enforcement points reconsidered, the registry returned to Rust, the rules moved into the type system |
| **DACC 1.3** | 2026-09-10 | Adversarial code checking closed six false promises with attacking tests; a minimal work layer and DACC's own plan in its own registry; extensions moved out of the normative core (decision 7); the markdown specification removed in favor of moving into the registry (decisions 6 and 9); commit rules (decision 8) |
| **DACC 1.4** | 2026-09-28 | A pilot on its own project (pilot B, wave 3): 62 invariants and 3 RFCs moved to typed records with code anchors; the "caught / missed" registry added to "Honest boundaries" |
| **DACC 1.5** | 2026-09-29 | Independent architecture review: real gaps separated from conscious compromises; the "Architectural balance" section added |
