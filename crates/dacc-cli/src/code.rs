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
pub const DIGEST_FAILED: Code = "digest-failed";
pub const DIGEST_NOT_UNDERSTOOD: Code = "digest-not-understood";
pub const CHANGELOG_STALE: Code = "changelog-stale";
pub const CHANGELOG_BLOCK: Code = "changelog-block";
pub const REGEN_FAILED: Code = "regen-failed";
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
pub const GENERATED_BY_PIN: Code = "generated-by-pin";
pub const SLICE_ID: Code = "not-slice-id";
pub const SLICE_NO_WORKS: Code = "slice-has-no-works";
pub const SLICE_ALREADY_CLOSED: Code = "slice-already-closed";
pub const WORK_IN_CLOSED_SLICE: Code = "work-in-closed-slice";
pub const TOIL_ABOVE_LOCAL: Code = "toil-above-local";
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
pub const REVIEW_NOT_DURABLE: Code = "review-not-durable";
pub const LOOSEN_SIGN_DONE: Code = "loosen-signature-not-for-done";
pub const NOTHING_TO_TAKE: Code = "nothing-to-take";
pub const VOID_POSITION: Code = "void-position-invalid";
pub const VOID_UNKNOWN_POSITION: Code = "void-unknown-position";
pub const VOID_NOT_A_REPAIR: Code = "void-not-a-repair";
pub const VOID_DOES_NOT_REPAIR: Code = "void-does-not-repair";
pub const VOID_NOT_NECESSARY: Code = "void-not-necessary";
pub const SINCE_INVALID: Code = "since-invalid";
pub const USAGE: Code = "usage";
pub const UNKNOWN_COMMAND: Code = "unknown-command";
pub const COMMAND_FAILED: Code = "command-failed";
pub const HOOK_FOREIGN: Code = "hook-not-ours";
pub const HOOK_NOT_WRITTEN: Code = "hook-not-written";
pub const PUSH_CHECK_REFUSED: Code = "push-check-refused";
pub const PUSH_REMOTE_UNKNOWN: Code = "push-remote-unknown";
pub const PUSH_VERDICT_MISSING: Code = "push-verdict-missing";
pub const PUSH_VERDICT_NOT_WRITTEN: Code = "push-verdict-not-written";

// Команда init.
pub const INIT_CONFIG_EXISTS: Code = "init-config-exists";
pub const INIT_REGISTRY_EXISTS: Code = "init-registry-exists";
pub const INIT_AGENTS_EXISTS: Code = "init-agents-exists";
pub const INIT_NO_AUTHOR: Code = "init-no-author";
pub const INIT_NO_COMMIT: Code = "init-no-commit";
pub const INIT_COMPILER_OLD: Code = "init-compiler-too-old";
pub const INIT_COMPILER_NOT_RUN: Code = "init-compiler-not-run";
pub const INIT_MANIFEST_FORM: Code = "init-manifest-form";
pub const INIT_NOT_WRITTEN: Code = "init-not-written";

// Команда run.
pub const RUN_VERB_REFUSED: Code = "run-verb-refused";
pub const RUN_ARG_REFUSED: Code = "run-arg-refused";
pub const RUN_NO_CARGO_TREE: Code = "run-no-cargo-tree";
pub const RUN_NOT_STARTED: Code = "run-not-started";
pub const RUN_NEXTEST_MISSING: Code = "run-nextest-missing";
pub const RUN_FAILED: Code = "run-failed";

// Команда sweep (чистка каталогов сборки).
pub const SWEEP_OFF: Code = "sweep-off";
pub const SWEEP_REFUSED: Code = "sweep-refused";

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

mod all;
pub use all::ALL;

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
