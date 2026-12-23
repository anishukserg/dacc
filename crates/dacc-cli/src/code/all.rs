//! Реестр кодов причин с описаниями: единственный перечень, тест в `code.rs`
//! отвергает повторное использование кода.

use super::*;

/// Реестр всех кодов с их смыслом. Каждый код встречается ровно один раз;
/// повторное использование кода с другим смыслом ломает тест. Рабочий код
/// читает реестр через [`find`]; полноту таблицы подсказок `hint::TABLE`
/// сверяет тест по этому же перечню.
pub const ALL: &[(&str, &str)] = &[
    (TIMEOUT_SECONDS, "commit: --timeout needs seconds"),
    (FORMAT_NOT_UTF8, "commit: --format value is not UTF-8"),
    (FORMAT_CHOICE, "commit/gate: --format needs json or text"),
    (FLAG_NEEDS_VALUE, "commit: a flag needs a value"),
    (UNKNOWN_ARGUMENT, "commit: unknown argument"),
    (MESSAGE_FILE_REQUIRED, "a readable message file is required"),
    (
        MESSAGE_CONFIG,
        "commit: the message rules cannot be read from the tree",
    ),
    (NO_PATHS_LISTED, "commit: no paths listed"),
    (
        NESTED_REPOSITORY,
        "commit: a path is, or lies in, a nested git repository",
    ),
    (REPO_DISCOVER, "commit: repository not discovered"),
    (
        CONFIG_KEY,
        "dacc.toml is refused: unknown, renamed or malformed key",
    ),
    (MESSAGE_REFUSED, "the message is refused by the form rules"),
    (
        LOCK_NOT_ACQUIRED,
        "commit: the commit lock was not acquired",
    ),
    (GIT_ADD_FAILED, "commit: git add failed on the listed paths"),
    (
        NOTHING_TO_COMMIT,
        "commit: nothing to commit in the listed paths",
    ),
    (COMMIT_FAILED, "commit: git commit failed"),
    (
        HEAD_NOT_READ,
        "commit: HEAD cannot be read after the commit",
    ),
    (LOG_NOT_OPEN, "commit: the log file cannot be opened"),
    (TRAILER_NEEDS_VALUE, "work: --trailer needs a trailer line"),
    (
        TRAILER_KEY_VALUE,
        "work: a trailer is not of the form Key: value",
    ),
    (WORK_NOT_IN_PLAN, "work: the work is not in the plan"),
    (WORK_STAGE, "work: the work is already in another stage"),
    (REVISION_NOT_COMMIT, "work: the revision is not a commit"),
    (
        COMMIT_NOT_ANCESTOR,
        "work, gate journal recheck: the commit is not in the history of HEAD",
    ),
    (
        COMMIT_NOT_BASED,
        "work, gate journal recheck: the commit has no trailer for the work",
    ),
    (TREE_NOT_READ, "work: the tree of the commit cannot be read"),
    (
        TREE_CHANGED,
        "work done: the listed files changed between the gate and the commit",
    ),
    (NO_PROOF, "work: no gate proof for the tree"),
    (
        FULL_TIER_FAILED,
        "work: the full gate tier did not pass on the tree",
    ),
    (REASON_REQUIRED, "work: --reason <reason> is required"),
    (FILE_NOT_READ, "where: the file cannot be read"),
    (DIRECTIVES_STALE, "emit: the agent directives are stale"),
    (WORKSPACE_STALE, "emit: the workspace snapshot is stale"),
    (
        WORKSPACE_NOT_READ,
        "emit: the workspace cannot be read by cargo metadata",
    ),
    (RULES_STALE, "emit: the rule projections are stale"),
    (
        RULES_NOT_READ,
        "emit: the rule records cannot be read for the projections",
    ),
    (
        RULE_PATH_NO_MEMBER,
        "emit: a known debt path lies in no workspace member",
    ),
    (
        DIGEST_FAILED,
        "digest: the read log names errors or failed tests",
    ),
    (
        DIGEST_NOT_UNDERSTOOD,
        "digest: the read log holds no recognized structure",
    ),
    (
        CHANGELOG_STALE,
        "emit: an upgrade-notes block of CHANGELOG.md differs from the upgrade! records",
    ),
    (
        CHANGELOG_BLOCK,
        "emit: CHANGELOG.md has no marked block for a release of the upgrade! records, or its markers are broken",
    ),
    (
        REGEN_FAILED,
        "emit all: a generator or regen_command failed; the files written before it are kept",
    ),
    (
        PACKAGED_MARKER_IN_TREE,
        "gate: a source tree holds Cargo.toml.orig, which switches check_crate!() off",
    ),
    (
        RULE_SCOPE_EMPTY,
        "gate: the scope of a rule matches no file in any workspace member, so the rule checks nothing",
    ),
    (
        DEBT_OVER_CAPACITY,
        "gate: the known debt of all rule records exceeds debt_capacity",
    ),
    (
        INTAKE_EXPIRED,
        "gate: an open intake is past its due date by the commit date",
    ),
    (
        LEVEL_UNMET,
        "gate: a level! record declares a level whose requirement is unmet",
    ),
    (KIND_UNKNOWN, "ls: the registry kind is unknown"),
    (
        CONTRACT_UNENFORCED,
        "slice close: the contract of the specification has no executor",
    ),
    (RECORD_NOT_FOUND, "show: the record is not in the registry"),
    (
        PROOF_RED_BEFORE,
        "work: a defect fix or an irreversible change lands only with a RedBefore proof",
    ),
    (
        PROOF_SUBJECT_REQUIRED,
        "work: a proof kind needs a non-empty subject",
    ),
    (PROOF_REPEATED, "work: a proof kind is stated once"),
    (
        RED_BEFORE_UNKNOWN,
        "work: RedBefore names no test of the commit tree",
    ),
    (
        RED_BEFORE_NOT_TEST_FILE,
        "work: the RedBefore test is not in a test file and cannot be laid over the parent",
    ),
    (
        RED_BEFORE_GREEN,
        "work: the RedBefore test does not fail on the parent of the commit",
    ),
    (
        RED_BEFORE_NOT_RUN,
        "work: the RedBefore test cannot be run on the parent of the commit",
    ),
    (
        RED_BEFORE_NONE_FOUND,
        "work: no test added or changed by the commit fails on its parent",
    ),
    (SLICE_ID, "slice: the id is not of the form s-slug"),
    (SLICE_NO_WORKS, "slice: the slice has no works"),
    (SLICE_ALREADY_CLOSED, "slice: the slice is already closed"),
    (
        WORK_IN_CLOSED_SLICE,
        "work new: the slice is closed and takes no new work",
    ),
    (
        TOIL_ABOVE_LOCAL,
        "work new: a Toil work cannot declare a radius above Local",
    ),
    (SLICE_UNFINISHED, "slice: the slice has unfinished works"),
    (
        OBLIGATION_NOT_REDEEMED,
        "slice close: an obligation of the slice's works is not redeemed",
    ),
    (
        IMPORT_UNATTESTED,
        "journal import: planned works have commits but no attested landing",
    ),
    (
        IMPORT_NO_COMMIT,
        "journal import: an attested work has no commit carrying its trailer",
    ),
    (
        IMPORT_BASIS,
        "journal import: the basis work cannot attest its own landing",
    ),
    (
        TOOL_VERSION_DRIFT,
        "the tree pins a dacc-work the tool does not work with: newer than the tool, of another major, or below 1.1",
    ),
    (
        GENERATED_BY_PIN,
        "emit: the generated files follow the pinned version of the tree, which is older than the tool",
    ),
    (JOURNAL_NOT_READ, "work: the journal cannot be read"),
    (JOURNAL_NOT_FOLD, "work: the journal does not fold"),
    (
        JOURNAL_DIRTY,
        "work: the journal has uncommitted changes in the working tree",
    ),
    (PLAN_NOT_READ, "work: the plan cannot be read"),
    (
        SUBSYSTEM_NOT_READ,
        "work: the subsystem taxon of the record cannot be read",
    ),
    (NOT_WORK_ID, "work: the id is not of the form w-slug"),
    (
        EVENT_NOT_WRITTEN,
        "work: the journal event cannot be written",
    ),
    (
        COMMIT_MESSAGE_NOT_WRITTEN,
        "work: the commit message cannot be written",
    ),
    (NOTHING_TO_IMPORT, "journal import: nothing to import"),
    (WIP_LIMIT, "work next: the WIP limit is reached"),
    (
        WORK_CLAIMED,
        "work: the work is claimed by another worktree",
    ),
    (CLAIM_NOT_WRITTEN, "work next: the claim cannot be written"),
    (
        CLAIM_CONTENDED,
        "work next: the claim keeps changing under contention",
    ),
    (
        SNAPSHOT_NOT_WRITTEN,
        "review snapshot: the snapshot commit or its ref cannot be written",
    ),
    (
        ADMISSION_DENIED,
        "work next: the admission forbids the handout",
    ),
    (
        LANDING_DENIED,
        "work land, gate journal recheck: the admission forbids the landing",
    ),
    (
        LOOSEN_DENIED,
        "work land, gate journal recheck: the commit loosens the ratchet and the profile lacks the loosen right",
    ),
    (
        UNLANDED_GRANT,
        "the rights in force include a widening of rights that no holder of the right landed",
    ),
    (
        APPROVED_THROUGH_UNRESOLVED,
        "the admission_approved_through boundary names no commit of the repository",
    ),
    (
        ROOT_NOT_LANDED,
        "work land, gate journal recheck: a root commit has no parent tree to read the rights in force from",
    ),
    (
        LOOSEN_UNSIGNED,
        "work land, gate journal recheck: the setting requires a signed loosening commit and it is not",
    ),
    (
        REVIEW_MISSING,
        "work land, gate journal recheck: the radius requires an independent review and the tree before the commit holds no review of the work",
    ),
    (
        REVIEW_NOT_INDEPENDENT,
        "work land, gate journal recheck: no review of the work satisfies the independence its radius requires",
    ),
    (
        REVIEW_OPEN_FINDINGS,
        "work land, gate journal recheck: a review of the work holds an open finding",
    ),
    (
        REVIEW_UNBOUND,
        "work land: no independent review of the work names the commit it read",
    ),
    (
        REVIEW_STALE,
        "work land: the landed tree differs from the tree of the commit the review read",
    ),
    (
        REVIEW_NOT_DURABLE,
        "work land, work done, gate journal recheck: the commit the review read is not in the history of the landing commit (a review snapshot is not)",
    ),
    (
        LOOSEN_SIGN_DONE,
        "work done: the setting requires a signed loosening commit, which does not exist before the commit",
    ),
    (NOTHING_TO_TAKE, "work next: no admissible work"),
    (
        VOID_POSITION,
        "journal void: a position is not of the form journal.toml#<N>",
    ),
    (
        VOID_UNKNOWN_POSITION,
        "journal void: the journal has no event at the position",
    ),
    (
        VOID_NOT_A_REPAIR,
        "journal void: the fold has no violations, so there is nothing to repair",
    ),
    (
        VOID_DOES_NOT_REPAIR,
        "journal void: the fold stays violated without the named events",
    ),
    (
        VOID_NOT_NECESSARY,
        "journal void: a named event is not needed for the repair",
    ),
    (
        SINCE_INVALID,
        "metrics: --since is neither a commit in the history of HEAD nor a calendar date",
    ),
    (USAGE, "work: invalid arguments"),
    (UNKNOWN_COMMAND, "the command is not in the command table"),
    (
        COMMAND_FAILED,
        "the command ended with a non-zero code and named no cause",
    ),
    (
        HOOK_FOREIGN,
        "hooks install: a hook file is not written by dacc",
    ),
    (
        HOOK_NOT_WRITTEN,
        "hooks install: a hook file cannot be written",
    ),
    (
        PUSH_CHECK_REFUSED,
        "push-check: a commit of the range or the tip did not pass",
    ),
    (
        PUSH_REMOTE_UNKNOWN,
        "push-check: the remote is not named, not set as upstream and not the only one",
    ),
    (
        PUSH_VERDICT_MISSING,
        "hook pre-push: a pushed commit has no push-check verdict of this version",
    ),
    (
        PUSH_VERDICT_NOT_WRITTEN,
        "push-check: the verdict file cannot be written",
    ),
    (INIT_CONFIG_EXISTS, "init: dacc.toml already exists"),
    (INIT_REGISTRY_EXISTS, "init: the registry directory already exists"),
    (INIT_AGENTS_EXISTS, "init: AGENTS.md already exists"),
    (INIT_NO_AUTHOR, "init: git user.name is not set"),
    (INIT_NO_COMMIT, "init: the repository has no commit"),
    (
        INIT_COMPILER_OLD,
        "init: the compiler of the tree is below the minimum version of DACC",
    ),
    (INIT_COMPILER_NOT_RUN, "init: rustc does not run in the tree"),
    (
        INIT_MANIFEST_FORM,
        "init: the form of the root manifest is not recognized",
    ),
    (INIT_NOT_WRITTEN, "init: a file cannot be written"),
    (
        SUBJECT_FORM,
        "message: subject is not in the form [TYPE](scope): summary",
    ),
    (TYPE_NOT_IN_SET, "message: the type is not in the set"),
    (
        SCOPE_NOT_AXIS,
        "message: the scope is not a subsystem axis value",
    ),
    (SUBJECT_PERIOD, "message: the subject ends with a period"),
    (SUBJECT_TOO_LONG, "message: the subject is too long"),
    (
        SUBJECT_BLANK_LINE,
        "message: a blank line must follow the subject",
    ),
    (
        BASIS_TRAILER_MISSING,
        "message: the basis trailer is missing",
    ),
    (
        TRAILER_FORM_INVALID,
        "message: a trailer is not in the form slug",
    ),
    (
        WORK_NOT_IN_TREE,
        "message: the work is not in the commit tree",
    ),
    (
        SLICE_NOT_IN_TREE,
        "message: the slice is not in the commit tree",
    ),
    (
        DELEGATED_REFUSED,
        "message: the subject is refused by the delegated command",
    ),
    (
        INQUIRY_LANDS_CODE,
        "message: an inquiry-only commit changes code outside the registry and Markdown",
    ),
    (
        LOOSENING_UNSTATED,
        "message: the commit loosens the ratchet without a Dacc-Loosen reason",
    ),
    (
        RUN_VERB_REFUSED,
        "run: the verb is not in the closed list of cargo verbs the runner starts",
    ),
    (
        RUN_ARG_REFUSED,
        "run: an argument changes what cargo or nextest executes, rewrites the tree or how the output reads (--config, -Z, --message-format, --fix, --open; for nextest also --cargo-message-format, --config-file, --tool-config-file, --archive-file, --binaries-metadata, --cargo-metadata, --debugger, --tracer)",
    ),
    (
        RUN_NO_CARGO_TREE,
        "run: cargo metadata names no target directory, so no log can be kept",
    ),
    (
        RUN_NOT_STARTED,
        "run: the log cannot be opened or cargo cannot be started",
    ),
    (
        RUN_NEXTEST_MISSING,
        "run: the nextest verb needs cargo-nextest, which is not installed",
    ),
    (RUN_FAILED, "run: cargo ended with a failure"),
    (
        SWEEP_OFF,
        "sweep: the key sweep_keep_days is not set in dacc.toml, so the build directory sweep is off",
    ),
    (
        SWEEP_REFUSED,
        "sweep: a build directory is refused (a symbolic link, the filesystem root, the home directory, the repository root or a directory without a profile)",
    ),
    (STEP_FAILED, "gate: a step failed"),
    (
        JOURNAL_EXECUTOR,
        "gate: a new journal event names no executor or one with no admission record",
    ),
    (
        BOOTSTRAP_UNJUSTIFIED,
        "gate: a new journal event is marked bootstrap, but its commit does not introduce admission_approved_through into a history that never had it",
    ),
    (
        HISTORY_EVIDENCE,
        "gate: a new landed event with evidence = history is not a restoration of a work done before the journal began, written by journal import",
    ),
    (START_ERROR, "gate: the gate cannot start"),
];
