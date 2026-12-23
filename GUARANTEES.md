# DACC: what is guaranteed and by what

*Why this exists and why it is arranged this way. The normative decisions are in the registry [doc](doc), the map is in [DACC.md](DACC.md); here is only the meaning, in ordinary words.*

---

## The problem

Engineering processes promise more than they deliver.

"Definition of Done" is a wiki text that nobody executes. "We document architecture decisions" is a folder whose last entry is a year old. "Technical debt is under control" is a tracker with eight thousand open entries that nobody reads. "Code review is mandatory" is an approval given two minutes after the request.

None of these statements is a lie. Each was true at the moment it was written. All of them stopped being true **silently** — because there was no link between the promise and the mechanism that holds it.

Here is what it looks like up close. An engineer renames the `PlanStep` struct to `ExecStep`. The compiler finds all two hundred places in the code that mention it and forces them to be fixed. But the document explaining why this struct is arranged this way still says `PlanStep`. The document did not break. Nobody opened it. A year later a person reads it and spends a day looking for a struct that does not exist.

On a ten-person project this is tolerable — everyone remembers how it should be. On a system of two hundred modules written by eight teams and a dozen AI agents, nobody remembers, and the divergence is discovered at the moment when the data format on disk has already changed incompatibly, and nobody made a decision about it.

---

## One idea

> **A rule is replaced by a form of record in which a violation cannot be typed.**

Everything else in DACC is a consequence.

Usually a methodology is a set of rules and a hope that they will be followed. Sometimes a check is added, and then the hope moves to the fact that the check will not be turned off. We try not to write the rule at all: to arrange the record so that the wrong thing **cannot be expressed**.

A rule has memory, and memory fails. A check has a switch, and the switch is forgotten to be turned back on. A form of record has neither: if the needed place in the record does not exist, it does not exist on Friday evening before the release either.

This is not idealism. It is already done in the languages we write in — and below we show exactly how.

---

## Why the compiler

This is the main question about the methodology, and the answer is simple.

### Docs as Code → **Docs as Compiled Code**

The "documentation as code" movement already happened, and it was a step forward: documentation moved into the repository, started going through review, being built in CI, versioned together with the code. It got the **process** of code.

But it never got the main property of code. The text can still drift from what it describes, and nobody notices — because the text breaks nothing. Review will pass it, CI will build it, git will store a lie with the same readiness as the truth.

We take the next step: documentation is not just processed like code — it **is code and compiles together with it**.

> **Docs as Code** gives documentation the process of code.
> **Docs as Compiled Code** gives it the responsibility of code.

Hence the property that documentation living apart from code does not have: **it stops building when what it references disappears**. The reference graph breaks, not the lie. You delete an annotated function — the reference to it stops building the same minute. You rename it, keeping the annotation — the prose with the old name will build; so will a perfectly formatted wrong decision.

### Code has tests. Documentation does not

Code is checked: the compiler, tests, linters, review. Documentation is not checked.

The compiler is tests for documentation. There is nowhere else to take them from.

### What it notices that a wiki does not

You renamed a page in the wiki — the links to it became broken. But you learn about it when someone clicks, shrugs and moves on. Maybe in a month. Maybe never.

You renamed a function in code — the program does not build. **Everyone** learns about it at once, because nobody can continue working until it is fixed.

The difference is not strictness, but **the moment**. A broken link in a wiki is a quiet problem that accumulates. A broken link in code is a loud problem that is fixed the same minute.

DACC makes references from documents into code real references. Not the text "see the PlanStep struct", but the same kind of reference that exists between functions. You delete what was referenced — it does not build. A document cannot survive the **deletion** of the code it references; it can survive a rename or a change of meaning, and that is the boundary of the mechanism.

### Three things the compiler catches

**A typo.** You wrote "decision № 21" meaning the twelfth. In an ordinary document it is just a number, and nobody notices. Here it is a build error with a hint: "no such thing, maybe you meant this?"

**A deletion.** You deleted an obsolete decision. The compiler instantly shows the list of all tasks and documents that referenced it. Not "someday someone will notice", but right now, the whole list.

**The incompatible.** This is the most interesting one, and it is below.

### Three ways to hold a rule

A rule can be held in three ways, and they differ not in strictness, but in what must break for the rule to stop working.

**Ask.** The rule is written in a document: "for a breaking change, attach migration steps". It is held by people's memory. It stops working when a person does not remember a document written a year ago by someone else. For an AI agent it does not work at all — it does not remember, it sees only what it was given.

**Check.** The rule is written in a document, and next to it is a check that looks for violations. It is held by the fact that the check was not turned off. It stops working on Friday evening, when it is turned off "for just this once".

**Make it impossible.** There is no rule at all — there is a form of record in which a violation cannot be typed. It is held by the fact that the text does not build. There is nothing to turn off.

DACC chooses the third way wherever it can. Not because the first two are bad, but because the third has no failure mode: it has no switch that can be forgotten to be turned back on.

Take the same rule about breaking changes. Instead of two separate fields — "breaking: yes" and "steps: …" — we have one construction, where the steps live **inside** the "breaking" mark. You cannot write "breaking" and not write the steps — not because it is forbidden, but because there is no such place in the record.

This is a plug and a socket. You do not need the rule "do not insert the plug the wrong way" and you do not need a controller watching. The form does not allow it.

### You have seen this trick in languages before

The idea is not ours. It is one of the main tricks of typed programming, and it has a name: **make wrong states unrepresentable**.

Twenty years ago code was full of "what if this is empty" checks:

```
if (user != null) { ... }
```

The rule was simple: "always check before use". It was held by memory and code review. One forgotten check — a crash at the client.

Then another approach appeared. A type that either contains a value or honestly declares that it is empty, and **does not let you reach the contents without handling both cases**. The rule "always check" disappeared — not because people started following it better, but because violating it became impossible: there is nowhere to get emptiness unnoticed.

The same story with enums instead of flags. Instead of a pair of fields "an error happened" and "the error text", where you can set the first and forget the second — one construction, where the text lives inside the "error" variant. The mismatch is not caught by a check; it has nowhere to be expressed.

There is a more general formulation — **parse, don't check**. A check answers "yes" or "no" and immediately forgets: the result stayed nowhere, and the next code along does not know again whether it was checked. Parsing turns data into a type that **carries the proof** inside itself: if you hold a `NonEmpty`, the list is non-empty — not because someone checked, but because this value could not have appeared otherwise.

Our records are arranged exactly this way. `Breaking::Yes { migration }` is not a checked state, it is a **parsed** state: whoever holds it already has the migration steps, there is nothing to ask.

More examples of the same trick with us:

- A task marked as an "investigation" has no field to declare that it adds code to the project. Not "adding is forbidden" — there is **nowhere to write** that you add. (That is the record; the commit that carries the work is a separate, weaker check — see the table.)
- A task for removing obsolete code takes a reference only from the list of what is actually declared obsolete. You cannot reference a live decision and call it cleanup: such a reference does not exist.
- A technical-debt record always has a discharge condition. There is simply no "someday" among the possible conditions.
- A lowering of risk requirements carries inside it a reference to a check proving isolation. There is nothing to lower "just because".

There is also a deep version of this thought, for those interested: in typed languages, a type is a statement, and a program that passes type-checking is its proof. "It built" literally means "it is proven". We use this for documentation: if the registry built, it is proven that all its references lead to existing places.

### What types do not catch

It is easy to overdo this here, so the boundary is named immediately.

Types catch **inconsistency**: a reference to nowhere, a forgotten case, two parts of a record contradicting each other, mixed-up entities. This is a huge class of errors, and it is exactly the one that kills documentation — it drifts away from the code piece by piece.

Types do not catch **stupidity**. A decision, perfectly formatted and wrong in substance, will build. A task that honestly references a suitable decision and does the wrong thing will build. A test written for show will build.

A functional style does not protect against a wrong algorithm — it protects against forgetting to handle a case. So here too: the compiler does not read our documentation and does not understand it. It checks that it is **consistent with the code**. These are different things, and the second is the only one that can be automated at all.

### Why you cannot just agree

An agreement is a rule without an executor. It holds while everyone remembers and nobody is in a hurry.

On Friday evening before the release it does not hold. And it is not a villain who breaks it: a person simply does not remember a document written a year ago by someone else. And an AI agent does not "remember" at all — it sees only what it was given. A rule that is not checked anywhere does not exist for an agent.

A check can be turned off. Nonexistent syntax cannot.

### We do not write documents in a programming language

An important caveat, because it sounds scarier than it is.

Prose stays prose. The rationale of a decision is ordinary text written in ordinary words, just lying inside a file with the `.rs` extension. Nobody makes you describe architecture with loops and conditions.

Only the **links** become code: a reference to another decision, a reference to a code fragment, a reference to a subsystem. A rename is done through the IDE, not by text search.

### Where we stop

Not everything lives in Rust, and the boundary is drawn by a simple sign: **how often it changes and who writes it**.

Decisions, specifications, tasks, debt records are written by a person when planning — units and tens of times a week. These are in Rust: a rebuild takes seconds, and in return we get everything described above.

The event journal — "took a task", "ran a check", "finished the work" — is written by the machine, from hooks and commands, thousands of times. These are ordinary text files: making a hook compile Rust would be torture without any benefit, because the journal has almost no links.

---

## What we choose

Eight contrasts. The right one is not useless — the left one matters more.

> **Unrepresentable matters more than forbidden.**
> A rule that can be broken will be broken sooner or later — not out of malice, but because it was forgotten. Where a violation can be made untypeable, there should be no rule.

> **Proof matters more than a claim.**
> "Done" is not a person's opinion, but passing a check with a saved result on a specific version of the code.

> **Reversibility matters more than an estimate.**
> We do not ask "how long will it take" — people answer that question badly. We ask "what will have to be fixed if the decision turns out wrong" — that question is answered reliably.

> **Origin matters more than priority.**
> Work derives from an accepted decision, not from a wish list. A task derivable from nothing is either illegal, or honestly named routine with a quota.

> **History matters more than status.**
> The state of work is not a field that gets overwritten, but a journal that gets appended to. Who, when and on what basis — data, not memories.

> **Checking capacity matters more than production speed.**
> The scarce resource is not writing code, but checking it. A process that accepts more work than it can check does not speed up: the queue just moves to where it is not visible.

> **A named price matters more than persuasiveness.**
> A decision without an explicitly named downside is not a decision, but advertising. A mechanism without a named boundary is not a guarantee, but a promise.

> **Named coverage matters more than the result.**
> A number without the command that produced it and without saying what the measurement does not see is not a measurement. "The check passed" on an empty set is not success, but the absence of a subject.

---

## Guarantees

Each line is a promise and what holds it. Five degrees, from strong to weak:

- **impossible** — the violation cannot be written, it will not build;
- **compiler** — the violation can be written, but the code will not build;
- **hook + gate** — it will build, but the gate refuses it at one of its points: the commit, `work land`, `cargo dacc push-check` (from 1.2.0) before the push; the pre-push hook only reads the verdicts of `push-check`. There is no server-side check, so a local bypass (`--no-verify`) is not caught after the push (see limitation `l-no-server-check`);
- **command** — the tool that writes the record refuses, but neither the hook nor the gate repeats the check, so a record written by hand passes;
- **on demand** — it can be silently bypassed.

The strength says what holds a promise; the **subject** says where its executor belongs. A rule about *form* (types, links, layout, sizes, references between documents) is judged by the compiler from one state; a rule about *behaviour* needs the code to run; a rule about a *transition* (what changed, in which direction, by whom) needs a pair of states and an author, which the compiler does not see. A form rule enforced outside the compiler — by a hook, the gate or a command — is a named debt with a reason, not a silent norm ([decision 59](doc/adr/adr-2026-059.rs)). The same axis is machine-visible: each gate step declares its subject in `cargo dacc help --format json`, and `cargo dacc survey` counts the rules and the steps by subject.

| Promise | Subject | What holds it |
|---|---|---|
| A document does not drift from the code silently: you delete an annotated piece of code — the references to it stop building | form | compiler — **only for deletion**: the registry's build script rescans the annotated directories, so even an incremental build fails; a rename that keeps the annotation, or a change of meaning, builds |
| Annotated code is referenced by some document | form | **on demand**: `cargo dacc drift` and `cargo dacc metrics` count the annotated pieces that no record references; nothing blocks them |
| A glossary term points at an existing type | form | compiler |
| A task references an existing decision | form | compiler |
| The registry enters the product without exceptions from its lints: the generated code is documented and suppresses only three lints outside the profile | form | hook + gate of DACC — **only for the decision-16 profile**; the clippy restriction group and the product's own lints are not checked. The generated reference modules allow `non_upper_case_globals` (the constants are named after record ids) and `unused_imports` (a kind with no records leaves its import unused); `declare_taxonomy!` and `declare_channels!` allow `non_upper_case_globals` and `non_snake_case` on their modules. None of the three is in the profile, so no forbid-level lint is suppressed |
| A breaking change carries a migration step | form | **impossible** otherwise |
| Obsolete-code cleanup references only what is declared obsolete | form | **impossible** otherwise |
| An investigation does not add code to the project | form, transition | **impossible** to declare: the `Inquiry` origin has no field for landing code. For the commit itself, hook + gate: a commit whose `Dacc-Work` trailers all name `Inquiry` works may change only the registry directory and `*.md` files (`inquiry-lands-code`) — **but** the registry directory holds Rust too, a commit that also names a non-`Inquiry` work or carries only a `Dacc-Slice` trailer is not covered, and `push-check` judges a range only for commits that pin `dacc-work` 1.0.0 or newer |
| Debt has a discharge condition | form | **impossible** otherwise; *but "until 2099" is a legal condition* |
| A lowering of requirements presents a proof | transition | **no mechanism in this edition** — the record carrying a proof of isolation is not built; the promise is named as a gap below |
| The decision a task references is still active | form | hook + gate |
| "Done" is confirmed: the set of checks is computed from risk, not assigned by the author | form | hook + gate |
| The check found a subject: "nothing found" is a separate answer, not counted as success | behaviour | hook + gate |
| A measurement result is reproducible: the coverage and the command are named | behaviour | hook + gate |
| A test is meaningful: it fails before the fix | transition | **command**, **and only for defect fixes and irreversible changes**: `work land` refuses a work of origin `Divergence` or `Defect` (a defect fix without a `limitation!` record), or of radius persistent or irreversible, without `--red-before`; it runs the named test on the parent commit with the commit's test files laid over it and refuses unless the test fails there, and the test must live in a test file. A build failure on the parent counts as failing, and nothing ties the failure to the defect being fixed. Neither the hook nor `push-check` re-runs it: a landed event written by hand carries no such check |
| A check catches introduced breakage (`--mutation-proof`, `--anti-vacuum`) | behaviour | **on demand**: the named subject is recorded on the landed event; nothing executes or verifies it, and any work may omit it |
| Strictness matches risk | form | hook + gate; **risk is marked by a person, understatement is caught partially** |
| Responsibility is on a human: an agent does not sign for a human | transition | hook + gate, **but who is an agent and who is a human is written by the executor itself** |
| The reviewer is independent of the author | transition | hook + gate, for the radius that requires a review: `work land` and `work done` refuse without a `review!` whose reviewer satisfies the radius's kind of independence against the author and the landing executor, and the gate repeats the same check for every new landed event (pre-commit, `work land` and the `push-check` range), so a landing written into the journal by hand is judged too. **But who the reviewer, the author and the executor are is written by the executor itself**; a landing restored with `evidence = "history"` is not rechecked for rights or independence, but the gate takes a new one only in the form `journal import` writes it (`history-evidence-invalid`): a commit of the journal alone, for a work with no other events, naming a commit of the history that no other work owns; that commit and every commit carrying the work's trailer must lie before the first commit that holds journal events; **a journal-only entry written by hand for a work done before the journal is indistinguishable from an import, and the human's word on which commit is the work's is not attested**; a push with `--no-verify` is caught by nothing: there is no server-side check (limitation `l-no-server-check`) |
| An agent does not take what its admission forbids | transition | hook + gate **on the way of handing out a task**; nothing prevents editing files past the handout |
| Accepted exceptions do not accumulate | transition | hook + gate **for the list of accepted violations**; temporarily disabled checks are not covered by this |
| The queue does not grow without bound | transition | hook + gate; **the limit is set by the very person it limits** |
| A disabled check will turn back on | transition | **on demand**: extending a disabling can be done endlessly, and it is legal |
| State is recoverable | transition | hook + gate; rewriting git history destroys the journal |
| The agent directives are fresh: `AGENTS.md` equals the generator's output | form | hook + gate (one of its steps); a tree without `AGENTS.md` skips the step and the verdict names it as not run, a tree that pins an older `dacc-work` than the tool skips it too (the pinned version leads the generated files, see the next row), and a commit that changes only the journal does not repeat it. Only `AGENTS.md` is checked |
| A tool does not work with a tree it cannot read, and a newer tool does not write what the pinned build reads: a `dacc-work` pin newer than the tool, of another major or below 1.1 is refused (`tool-version-drift`); a pin older than the tool, of its major and from 1.1, is worked with, and `AGENTS.md`, the workspace snapshot, the rule projections and the upgrade-notes blocks stay as the pinned release left them | behaviour | hook + gate, **for what the tool compares**: the gate, the mutating commands and every kind of `emit`, `--check` included, compare the tool with the `dacc-work` version in `Cargo.lock` before they write anything (`commit` also with `--no-regen`); with an older pin `commit` and `work done` do not regenerate (`regen_command` still runs), the gate names the steps `directives`, `workspace`, `rules projections` and `changelog` as not run with the reason, `status` shows a `generated:` line instead of a stale list, and `emit` refuses with `generated-by-pin` while `emit --check` answers that it does not judge. **But** a tree without `Cargo.lock` or without a `dacc-work` entry has no measure and is never compared; a pre-release is compared by its number; the tool version can be set by `DACC_TEST_TOOL_VERSION` in a debug build only; and the journal keys the tool writes are held by a test, not by the pin (`journal_written_keys`) |
| A record written in the 1.1 form builds on every 1.x release without edits | form | hook + gate: the frozen sample [`examples/frozen-registry`](examples/frozen-registry) holds a record of every kind (every origin of work, every kind of journal event, every outcome of an intake) and is a workspace member, so every gate run builds it; a test fails when any of its files changes (an FNV-1a hash of the paths and contents), and another test reads it with the tool's own commands. A new required field in any record schema, or a record macro that stops accepting the form, breaks the build of the sample. **But** the sample is edited by the person it limits: the hash is a constant in a test of the same tree, and changing both passes the gate, so the promise rests on the rule that only a decision with a major bump may change the sample; the optional section after `;` has one live field today, `action` of `upgrade!`, so what reaches the record from it is held by the `compile_fail` attacks on the macros and by a test of DACC's own registry, not by a record of the sample (its records leave the field out and read as `Unmarked`); `rule!`, `intake!` and `guarantee!` have a fixed field order and no section, and values nested in a record (`Rights`, `Finding`, `Known`, the fields of an enum variant) have no optional mechanism: a new field there breaks the sample, which is the signal, not a way around it |
| A registry whose only dependencies are `dacc` and `chrono` builds, and its `lib.rs` includes everything the scan generates with one line; the old form with the layer crates and the list of includes builds as before | form | compiler + hook + gate: `dacc::emit_registry` and `dacc::emit_markup` write the generated code with the layers named through the hidden module `dacc::__layers` (a token-level rewrite of the leading name of a path; string literals and prose are untouched), and `emit_registry` writes `dacc-registry.rs`, one `include!` per generated file, so a new generated file does not change `lib.rs`; tests compare that file with the real listing of `OUT_DIR` and the facade output with the direct one; the frozen sample [`examples/frozen-facade`](examples/frozen-facade) is a workspace member built in every gate run next to the old-form sample, and a second FNV-1a hash and a shape test keep it facade-only. **But** the mode is chosen by the entry point, not by the manifest: a facade-only registry whose `build.rs` calls `dacc_scan::emit_registry`, or the lower-level `emit_refs`, `emit_anchors`, `emit_derived`, gets the direct names and does not build (a compile error, not a silent gap); the layers the rewrite knows are a table in `dacc-scan` that the facade module has to mirror, and a template that names a layer outside it breaks the sample only if the sample runs that template; `cargo dacc work new` reads the registry manifest line by line (a `dacc-work` dependency means the direct form, otherwise a `dacc` dependency means the facade form), so a manifest it cannot read that way gets the direct form; and the samples are edited by the person they limit, as with the 1.1 form above |
| An `upgrade!` record says whether the project must act, and from 1.1 its `how` text is at most 900 bytes | form | hook + gate, **for DACC's own registry only**: the optional field `action` (`Required`, `None`, or `Unmarked` for a record of the old form) is written in the section after `;`; a test of the registry crate fails on an unmarked record of 1.0 or newer and on a `how` over 900 bytes (counted in bytes, not characters) in a record of 1.1 or newer, and `compile_fail` attacks hold the section (an unknown value, a repeated field and a text in place of a value do not build). `cargo dacc upgrade [<from>] <to>` shows the required records first with their `how` and the others one line each, within the 8 KB ceiling of the reading commands (when the `how` texts of all the required do not fit, it shows none of them: the required go one line each with the way to read the `how`), and `cargo dacc ls upgrade --status required` lists them; an unmarked record counts as required. **But** a project's own `upgrade!` records are its business (decision 76): the limit and the marks are not a refusal of the gate or of the build for it; whether a record needs an action is a judgement written by a person, and nothing checks it against what the release does: a record marked `None` by mistake is read by nobody; the records of 1.0 and older keep their long `how`, so for a wide range the answer names every required record in one line and leaves the `how` to `cargo dacc show <id>` or `--full` |
| The adversarial checks keep running: removing an attack is noticed | behaviour | hook + gate: the gate counts the passed `compile_fail` doctests with their error codes checked. `doctest_floor` set in `dacc.toml` is an exact number on the development toolchain and on the minimum supported version (fewer or more refuses); unset, it is a lower bound of 20. The minimum-version run belongs to the full tier (`work land`), not to the commit hook. A commit whose paths are all registry records takes the shorter records tier (ADR-2026-077) and does not run the attacks either: it changes no code, and a `compile_fail` fence written inside a record's text would move the exact floor unseen until the next commit of code or `work land` runs the count. **The floor counts, it does not identify**: swapping one attack for another keeps the number, and the number is edited by the person it limits |
| The tests keep running: a tree whose tests did not run is noticed (from 1.2.0) | behaviour | hook + gate, **only where `tests_floor` is set in `dacc.toml`**: the gate takes the number of passed tests from the nextest Summary and refuses a number below the floor, naming both; a `runner` or an alias in `.cargo/config.toml` of the tree that exits with 0 and runs nothing gives 0 tests. The floor is a lower bound, compared on a full run without a commit test profile (a landing, `gate --full`; on the test machine too); the commit tier with a profile, the records tier and a project with `gate_command` (the project command replaces the test step) do not compare it, and the verdict says so; the step pins `--success-output=never`, so a passing test cannot inflate the number by printing a Summary line. Lowering or removing the key is a loosening. **But** the floor does not catch the aliases of `fmt`, `clippy` and `deny`, a tree that prints a summary of its own, a floor lowered in a tree without history, or the commit tier with a profile (limitation `l-cargo-config-residual`, accepted); without the key nothing is checked |
| A test target with a `main` of its own is not skipped silently (from 1.2.0) | behaviour | hook + gate, **a refusal by default**: a manifest of a workspace member that declares `harness = false` for a target (`[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]`) which the key `harness_false_targets` of `dacc.toml` does not name (`target`, `member/target` or `member/kind/target`; a name must match exactly one target of the workspace, and a name that matches two or more refuses, advising the narrowest form that tells them apart) refuses the test step before nextest starts, naming the target; a name in the key with no such target refuses, and so does a manifest that writes `harness = false` in a form the check does not read; the check is the same for the local step and the test machine, and a project with `gate_command` replaces the step. Adding a name to the key is a loosening. **But** a named target is the owner's word: one that stays silent on `--list` is not run, and only `tests_floor` catches it, if its tests were already in the number (limitation `l-harness-named-silent`, accepted) |
| Navigation does not require file search | behaviour | **on demand**: nobody forbids `grep`, the answer is just worse |

A local check is bypassed with one flag, and DACC has no server of its own. Hence the checks sit at four points of one list of gate steps: the compiler (the registry builds or it does not), the commit, `work land`, and `cargo dacc push-check` before the push (the pre-push hook refuses a commit without its verdict). A fifth point, the nightly tier (coverage, mutations, decision 83), runs by hand or from the scheduler of the machine with `cargo dacc gate --nightly`; it has no thresholds until the first measurement, and its coverage step needs the rustup component `llvm-tools-preview` and refuses with one line without it. What remains is the **residual risk**: a local bypass (`--no-verify`), an edit on the GitHub site and a merge by the button are not caught, and no check of a tree is independent of the tree's own gate: a change that weakens the gate is judged by the weakened gate, and only review remains (limitation `l-no-server-check`). A project that wants a server check may call, in an optional runner of its own, the commands that judge a given range: `cargo dacc gate --full`, `cargo dacc msg-check --range <before>..<after>`, `cargo dacc gate --journal-only --base <before> --at <after>`; the runner has no list of steps of its own. `push-check` is not for it: it works before the push, and after the push its range is empty.

### What is attacked, promise by promise

The promises above with the strength "impossible" or "compiler" are registered in the `guarantee/` directory of the registry (decision 41): each record carries the promise text, a path to the attacking `compile_fail` test and a path to its positive control. Both are paths to generated constants — a dangling reference does not compile, so a promise whose attack was deleted is unrepresentable in the registry. That the attack still runs and fails to compile for the declared reason is a different check, held by the gate's attack count (see the table).

Seven of the eight such promises have a record. The eighth — **a lowering of requirements presents a proof** — is a named gap: no record in this edition carries a proof of isolation inside it, so there is nothing for an attack to try. It stands as a gap here rather than as a guarantee without an attack.

---

## What we do not guarantee

- **That the goal is meaningful.** We check that it is measurable, not that it is useful. Product research is not replaced.
- **That the decision is justified.** A formally correct record written for the right to start work passes all checks.
- **That the estimate is correct.** We replaced the estimate with a forecast from past data. On a new area there is no data, and the forecast honestly refuses to answer.
- **That discipline will hold.** We make violations visible as a number, not prevented.
- **That the bottleneck will disappear.** We show the shortage of reviewers. We do not create people capable of checking the data format.
- **That the executor is who it is named.** The "an agent did this" record is written by the executor itself. An agent under a human's account is indistinguishable from a human, and all the agent rules do not fire on it.
- **That the auditor is independent.** We took the "risk determines the volume of checks" scheme from aviation and the auto industry, where an external certifying authority stands behind it. With us, the checker and the checked are one company. Hence the next section.
- **That this will fit you.** Below a certain scale the costs exceed the benefit.

### How to formally comply with everything and hollow out the meaning

Named here because the unnamed cannot be cured. All five work against the current edition.

1. **Split the irreversible into a chain of reversible ones.** Add a field behind a switch — a trifle. Turn the switch on — a trifle. Remove the old code — a trifle. Each step honestly passes the reversibility check, and in total the data format is changed without a single decision and without strengthened checks.
2. **Overstate the checking capacity.** The unfinished-work limit is computed from the declared capacity, and the capacity is declared by the very person it limits.
3. **Declare everything an external order.** Only that the fields are non-empty is checked. Any work becomes legal without a decision.
4. **Make the self-check formal.** A test that fails on an environment variable. Formally, "the check can find errors".
5. **Take the risky out from under the general rules.** Exceptions from the minimal level are legal and extendable: an exception has a term, but it can be extended any number of times.

The common trait: none of these ways violates any rule. They are caught not by a mechanism, but by a person reading the markup — that is, by the very external auditor we do not have.

---

## What it looks like in work

An AI agent opens an unfamiliar project. Instead of wandering through folders:

```
$ cargo dacc where --file crates/wal/src/record.rs
```

The answer: whose module this is and who owns it; which decision governs this file and what it directly forbids; which statements must hold here; who is already working on this place; which checks will have to be passed; and — directly — that under its admission this work cannot be done, because changing the journal record format is irreversible.

It learns this **before the first edit**, not after a broken build.

A person looks a week later at what is happening:

```
$ cargo dacc drift
```

The answer: the list of annotated pieces of code that no document references. Not "all good" and not "all bad" — a concrete number, each unit of which can be reduced. Cancelled decisions whose old code was never removed, and exceptions that are about to expire, are not in this answer: `drift` reports only the annotated code nobody references.

---

## Where this came from

The "risk level determines the volume of mandatory checks" scheme is from the aviation standard DO-178C, where with growing risk the requirement grows first of all for the **independence** of the reviewer. The rule "a level can be lowered only by presenting a proof of isolation" is from the automotive ISO 26262. Dividing decisions by reversibility is from Amazon's practice and Fowler's definition of architecture. Subsystem ownership with a veto is from the Linux kernel maintainer model. The mandatory removal of replaced code and the rule "the migration is done by the one who declared it obsolete" are from Google's practice. A hard limit on the number of open defects is from Microsoft's practice. A bounded lifetime of an unprocessed request is from Shape Up. Limiting unfinished work and a forecast instead of estimates are from the Kanban tradition.

Each of these mechanisms has a known failure mode, and it is written next to the mechanism. Risk grading leads to understating risk. Stop policies do not work because they belong to engineers, not to the organization. Metrics that become targets stop being measurements. We do not think we will do it better; we think this had to be said in advance.

Five mechanisms are hypotheses: the drift index as a governing metric, the computed checking capacity, refusing to hand out work by admission, the debt ledger with a limit and a mandatory discharge condition, the journal as the only carrier of work state. Each carries a failure criterion declared in decision 52 before any check; a prototype is not a check.

An architecture review split the mechanics into confirmed gaps and declared boundaries (the table is in DACC.md, "Architectural balance"). Its two real gaps are closed: the facade expands the `$crate` of the facade, so a consumer pulls only `dacc` (`s-facade-single-dependency`), and a `Toil` work that is not landed yet cannot declare a radius above `Local`, so a new routine edit cannot touch the public API (`s-toil-radius`); the norm directs new work and does not rewrite the past: a work landed before it is not judged (`w-toil-landed-radius`).

Separately — what is checked and with what strength. The specification was read by four independent reviewers with different tasks: look for contradictions, check feasibility, attack the honesty of the promises, assess applicability. They found several guarantees that did not exist: the central mechanism linking a document to code was described so that it would not work at all; checks declared as compiler-level were not performed by the compiler. Everything is fixed or moved to the section about the uncovered. But the fact itself matters more: **these defects lived in the text for several edits and were found only when the reading was given to someone other than the author.**

---

## Where to start

Not with roles and not with rituals. With one question about your project:

**Are there changes in it that cannot be undone by the next commit?**

The data format on disk. The protocol spoken by what is already installed at clients. The schema in which someone else's data already lies. A migration after which the previous state does not exist.

If not — you probably do not need DACC, and that is an honest answer. If yes, the next step is not full adoption, but a survey: the `cargo dacc survey` command shows what the project has: the number of crates, sources and annotated places, the dependencies between `dacc-*` crates, the registry records and works, and how concentrated the git history is among authors. It does not find the irreversible places — that is the question above, and the answer is yours. It changes nothing in the project.

Then — by levels, one subsystem at a time. A level is declared for a subsystem, not for a project: one can work at full strictness, another can stay under observation indefinitely if it will be deleted soon anyway. The only rule: a level can only grow, and lowering it is a decision that stays in the registry and will surface at the next review.

In detail: [DACC.md](DACC.md) — the map of the methodology; decisions and specifications — the registry [doc](doc). The adoption path, the sources and the failure modes of each mechanism move into the registry.

---

*DACC is a working draft. It is not adopted anywhere and is checked only by reading: one independent review in four pairs of eyes. If you find a mechanism that does not work for you, that is more valuable than a mechanism that works: the second we assumed, the first we did not.*
