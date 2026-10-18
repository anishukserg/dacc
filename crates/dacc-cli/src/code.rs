//! Стабильные коды причин отказа (решение 22).
//!
//! Код — контракт, а не фраза: перевод и переформулировка текста его не меняют.
//! Код печатается рядом с текстом человеку и входит в машинный вывод. Каждый
//! код уникален и несёт ровно один смысл; реестр [`ALL`] — единственный
//! перечень, и тест отвергает повторное использование кода.

/// Код причины отказа: kebab-case, уникальный по всему инструменту.
pub type Code = &'static str;

/// Код возврата `commit`, когда по путям нечего коммитить. Не 1: единица —
/// код отказа команд work и slice, и они возвращают код `commit` как есть.
pub const EXIT_NOTHING_TO_COMMIT: u8 = 5;

// Команда commit.
pub const TIMEOUT_SECONDS: Code = "timeout-not-seconds";
pub const FORMAT_NOT_UTF8: Code = "format-value-not-utf8";
pub const FORMAT_CHOICE: Code = "format-invalid";
pub const FLAG_NEEDS_VALUE: Code = "flag-needs-value";
pub const UNKNOWN_ARGUMENT: Code = "unknown-argument";
pub const MESSAGE_FILE_REQUIRED: Code = "message-file-required";
pub const MESSAGE_CONFIG: Code = "message-config-invalid";
pub const NO_PATHS_LISTED: Code = "no-paths-listed";
pub const NESTED_REPOSITORY: Code = "nested-repository";
pub const REPO_DISCOVER: Code = "repo-not-discovered";
pub const CONFIG_KEY: Code = "config-key";
pub const MESSAGE_REFUSED: Code = "message-refused";
pub const LOCK_NOT_ACQUIRED: Code = "lock-not-acquired";
pub const GIT_ADD_FAILED: Code = "git-add-failed";
pub const NOTHING_TO_COMMIT: Code = "nothing-to-commit";
pub const COMMIT_FAILED: Code = "commit-failed";
pub const HEAD_NOT_READ: Code = "head-not-read";
pub const LOG_NOT_OPEN: Code = "log-not-open";

// Команды work и slice.
pub const TRAILER_NEEDS_VALUE: Code = "trailer-needs-value";
pub const TRAILER_KEY_VALUE: Code = "trailer-key-value-form";
pub const WORK_NOT_IN_PLAN: Code = "work-not-in-plan";
pub const WORK_STAGE: Code = "work-stage-invalid";
pub const REVISION_NOT_COMMIT: Code = "revision-not-commit";
pub const COMMIT_NOT_ANCESTOR: Code = "commit-not-in-history";
pub const COMMIT_NOT_BASED: Code = "commit-not-based-on-work";
pub const TREE_NOT_READ: Code = "tree-not-read";
pub const TREE_CHANGED: Code = "tree-changed-during-gate";
pub const NO_PROOF: Code = "no-proof";
pub const FULL_TIER_FAILED: Code = "full-tier-failed";
pub const REASON_REQUIRED: Code = "reason-required";
pub const PROOF_RED_BEFORE: Code = "red-before-required";
pub const FILE_NOT_READ: Code = "file-not-read";
pub const DIRECTIVES_STALE: Code = "directives-stale";
pub const WORKSPACE_STALE: Code = "workspace-stale";
pub const WORKSPACE_NOT_READ: Code = "workspace-not-read";
pub const RULES_STALE: Code = "rules-stale";
pub const RULES_NOT_READ: Code = "rules-not-read";
pub const RULE_PATH_NO_MEMBER: Code = "rule-path-no-member";
pub const CHANGELOG_STALE: Code = "changelog-stale";
pub const CHANGELOG_BLOCK: Code = "changelog-block";
pub const PACKAGED_MARKER_IN_TREE: Code = "packaged-marker-in-tree";
pub const RULE_SCOPE_EMPTY: Code = "rule-scope-empty";
pub const DEBT_OVER_CAPACITY: Code = "debt-over-capacity";
pub const INTAKE_EXPIRED: Code = "intake-expired";
pub const LEVEL_UNMET: Code = "level-unmet";
pub const KIND_UNKNOWN: Code = "kind-unknown";
pub const CONTRACT_UNENFORCED: Code = "contract-unenforced";
pub const RECORD_NOT_FOUND: Code = "record-not-found";
pub const PROOF_SUBJECT_REQUIRED: Code = "proof-subject-required";
pub const RED_BEFORE_UNKNOWN: Code = "red-before-unknown";
pub const RED_BEFORE_NOT_TEST_FILE: Code = "red-before-not-test-file";
pub const RED_BEFORE_GREEN: Code = "red-before-green";
pub const RED_BEFORE_NOT_RUN: Code = "red-before-not-run";
pub const RED_BEFORE_NONE_FOUND: Code = "red-before-none-found";
pub const PROOF_REPEATED: Code = "proof-kind-repeated";
pub const IMPORT_UNATTESTED: Code = "import-unattested";
pub const IMPORT_NO_COMMIT: Code = "import-no-commit";
pub const IMPORT_BASIS: Code = "import-basis";
pub const TOOL_VERSION_DRIFT: Code = "tool-version-drift";
pub const SLICE_ID: Code = "not-slice-id";
pub const SLICE_NO_WORKS: Code = "slice-has-no-works";
pub const SLICE_ALREADY_CLOSED: Code = "slice-already-closed";
pub const SLICE_UNFINISHED: Code = "slice-unfinished";
pub const OBLIGATION_NOT_REDEEMED: Code = "obligation-not-redeemed";
pub const JOURNAL_NOT_READ: Code = "journal-not-read";
pub const JOURNAL_NOT_FOLD: Code = "journal-not-folding";
pub const JOURNAL_DIRTY: Code = "journal-dirty";
pub const PLAN_NOT_READ: Code = "plan-not-read";
pub const SUBSYSTEM_NOT_READ: Code = "subsystem-not-read";
pub const NOT_WORK_ID: Code = "not-work-id";
pub const EVENT_NOT_WRITTEN: Code = "event-not-written";
pub const COMMIT_MESSAGE_NOT_WRITTEN: Code = "commit-message-not-written";
pub const NOTHING_TO_IMPORT: Code = "nothing-to-import";
pub const WIP_LIMIT: Code = "wip-limit";
pub const WORK_CLAIMED: Code = "work-claimed";
pub const CLAIM_NOT_WRITTEN: Code = "claim-not-written";
pub const CLAIM_CONTENDED: Code = "claim-contended";
pub const SNAPSHOT_NOT_WRITTEN: Code = "snapshot-not-written";
pub const ADMISSION_DENIED: Code = "admission-denied";
pub const LANDING_DENIED: Code = "landing-denied";
pub const LOOSEN_DENIED: Code = "loosen-denied";
pub const UNLANDED_GRANT: Code = "unlanded-grant";
pub const ROOT_NOT_LANDED: Code = "root-not-landed";
pub const APPROVED_THROUGH_UNRESOLVED: Code = "approved-through-unresolved";
pub const LOOSEN_UNSIGNED: Code = "loosen-unsigned";
pub const REVIEW_MISSING: Code = "review-missing";
pub const REVIEW_NOT_INDEPENDENT: Code = "review-not-independent";
pub const REVIEW_OPEN_FINDINGS: Code = "review-open-findings";
pub const REVIEW_UNBOUND: Code = "review-unbound";
pub const REVIEW_STALE: Code = "review-stale";
pub const LOOSEN_SIGN_DONE: Code = "loosen-signature-not-for-done";
pub const NOTHING_TO_TAKE: Code = "nothing-to-take";
pub const VOID_POSITION: Code = "void-position-invalid";
pub const VOID_UNKNOWN_POSITION: Code = "void-unknown-position";
pub const VOID_NOT_A_REPAIR: Code = "void-not-a-repair";
pub const VOID_DOES_NOT_REPAIR: Code = "void-does-not-repair";
pub const VOID_NOT_NECESSARY: Code = "void-not-necessary";
pub const USAGE: Code = "usage";
pub const UNKNOWN_COMMAND: Code = "unknown-command";
pub const COMMAND_FAILED: Code = "command-failed";
pub const HOOK_FOREIGN: Code = "hook-not-ours";
pub const HOOK_NOT_WRITTEN: Code = "hook-not-written";

// Проверка сообщения.
pub const SUBJECT_FORM: Code = "subject-form-invalid";
pub const TYPE_NOT_IN_SET: Code = "type-not-in-set";
pub const SCOPE_NOT_AXIS: Code = "scope-not-axis";
pub const SUBJECT_PERIOD: Code = "subject-ends-with-period";
pub const SUBJECT_TOO_LONG: Code = "subject-too-long";
pub const SUBJECT_BLANK_LINE: Code = "subject-blank-line-missing";
pub const BASIS_TRAILER_MISSING: Code = "basis-trailer-missing";
pub const TRAILER_FORM_INVALID: Code = "trailer-form-invalid";
pub const WORK_NOT_IN_TREE: Code = "work-not-in-tree";
pub const SLICE_NOT_IN_TREE: Code = "slice-not-in-tree";
pub const DELEGATED_REFUSED: Code = "subject-refused-by-command";
pub const INQUIRY_LANDS_CODE: Code = "inquiry-lands-code";
pub const LOOSENING_UNSTATED: Code = "loosening-unstated";

// Калитка.
pub const STEP_FAILED: Code = "step-failed";
pub const JOURNAL_EXECUTOR: Code = "journal-executor-unknown";
pub const BOOTSTRAP_UNJUSTIFIED: Code = "bootstrap-unjustified";
pub const HISTORY_EVIDENCE: Code = "history-evidence-invalid";
pub const START_ERROR: Code = "start-error";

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
        CHANGELOG_STALE,
        "emit: an upgrade-notes block of CHANGELOG.md differs from the upgrade! records",
    ),
    (
        CHANGELOG_BLOCK,
        "emit: CHANGELOG.md has no marked block for a release of the upgrade! records, or its markers are broken",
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
        "the tool and the tree pin different dacc-work versions",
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

/// Статический код по тексту, прочитанному из вывода хука: `None`, если такого
/// кода в реестре нет.
pub fn find(text: &str) -> Option<Code> {
    ALL.iter().map(|(code, _)| *code).find(|code| *code == text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Реестр не переиспользует код с другим смыслом: каждый код один, и ни
    /// один код не остался вне реестра (константа без записи — тоже отказ).
    #[test]
    fn every_code_is_registered_once() {
        let codes: Vec<&str> = ALL.iter().map(|(code, _)| *code).collect();
        let unique: BTreeSet<&str> = codes.iter().copied().collect();
        assert_eq!(unique.len(), codes.len(), "a code is used more than once");
    }

    /// Константа кода без записи в реестре — тоже дыра: по тексту этого файла
    /// каждая `pub const …: Code` обязана стоять в [`ALL`], иначе таблица
    /// подсказок не увидит её при проверке полноты.
    #[test]
    fn every_code_constant_is_in_the_registry() {
        let source = include_str!("code.rs");
        for line in source.lines() {
            let Some(rest) = line.strip_prefix("pub const ") else {
                continue;
            };
            let Some((_, value)) = rest.split_once(": Code = \"") else {
                continue;
            };
            let value = value.trim_end_matches("\";");
            assert!(
                ALL.iter().any(|(code, _)| *code == value),
                "code {value} is a constant but not in ALL"
            );
        }
    }
}
