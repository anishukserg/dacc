//! Подсказки исправления по коду отказа (ADR-2026-064): строка `fix:` в ответе
//! команды. Одна таблица на все коды реестра [`crate::code::ALL`]: у кода либо
//! точная команда или правка, либо явное «исправления нет» с причиной. Полноту
//! держит тест `table_covers_every_code`: новый код без записи не проходит
//! сборку тестов — правило держится механизмом, а не памятью.

use crate::code::{self, Code};

/// Что агент делает с отказом.
pub(crate) enum Hint {
    /// Команда или правка, одна на код.
    Fix(&'static str),
    /// Исправление зависит от текста причины; `None` — в этом тексте его нет.
    Derive(fn(&str) -> Option<String>),
    /// Исправление зависит от текста причины и есть при любом тексте.
    Always(fn(&str) -> String),
    /// Механического исправления нет; причина, почему, — для читателя таблицы
    /// и теста полноты, в рабочем коде не читается.
    No(
        #[cfg_attr(
            not(test),
            expect(dead_code, reason = "причину читает только тест полноты таблицы")
        )]
        &'static str,
    ),
}

use Hint::{Always, Derive, Fix, No};

const EXECUTOR: &str = "git config dacc.executor <profile>  # a profile that holds the right; DACC_EXECUTOR overrides it";
const PROOF_FORM: &str = "--red-before <bin>::<fn>";
const RECHECKED_FIX: &str = "remove the hand-written landed event from the journal and land the work with cargo dacc work land or work done under a profile that satisfies the refusal";

/// Дополнение совета пересмотра для отказа привязки ревью: приземление, сделанное до
/// решения 80, закрывает граница истории, а не переписанное событие журнала.
const HISTORY_BOUNDARY: &str = "; a landing made before decision 80 on a review snapshot is not hand-written: it is closed by review_binding_through in dacc.toml, a boundary a profile holding loosen lands (u-1-1-0-review-binding-through)";

const HISTORY_FIX: &str = "restore from history only a work landed before the journal began, with cargo dacc journal import --work <basis> --land <w-slug>[=<commit>] in a commit of its own; remove the hand-written landed event, and land a work done later with cargo dacc work land or work done";

/// Конец совета об устаревшем порождённом файле: `emit` исправляет файл в
/// дереве, но команда коммита берёт в коммит только названные пути, и повтор
/// вызова с теми же путями снова получает тот же отказ. Тот же текст стоит в
/// записях таблицы четырёх кодов устаревшего порождённого.
const NAME_THE_FILE: &str = ", and name the regenerated file among the commit paths";

/// Таблица подсказок: код отказа и его исправление.
pub(crate) const TABLE: &[(Code, Hint)] = &[
    // Команда commit.
    (code::TIMEOUT_SECONDS, Fix("pass --timeout <seconds>, for example --timeout 600")),
    (code::FORMAT_NOT_UTF8, Fix("pass --format json or --format text")),
    (code::FORMAT_CHOICE, Fix("pass --format json or --format text")),
    (code::FLAG_NEEDS_VALUE, Derive(flag_value)),
    (code::UNKNOWN_ARGUMENT, Fix("cargo dacc help")),
    (code::MESSAGE_FILE_REQUIRED, Fix("pass the message as -m \"<subject>\" -m \"Dacc-Work: <w-slug>\" or write it to a file and pass -F <message-file>")),
    (code::MESSAGE_CONFIG, No("the reason names the config or taxonomy file that cannot be read; repair that file")),
    (code::NO_PATHS_LISTED, Always(no_paths)),
    (code::NESTED_REPOSITORY, Fix("drop the nested repository (a worktree under .claude/worktrees, a clone) from the path list, or add it to .gitignore")),
    (code::REPO_DISCOVER, Fix("run the command inside the git repository")),
    (code::CONFIG_KEY, Always(config_key)),
    (code::MESSAGE_REFUSED, No("the fix is chosen by the code of the first problem, which replaces this code in the verdict")),
    (code::LOCK_NOT_ACQUIRED, Fix("repeat the command when the other cargo dacc process ends, or pass a longer --timeout <seconds>")),
    (code::GIT_ADD_FAILED, No("git names the cause in the output above")),
    (code::NOTHING_TO_COMMIT, No("the listed paths have no changes; there is nothing to repair")),
    (code::COMMIT_FAILED, No("no cause was found in the hook output; read the lines above or the full output file")),
    (code::HEAD_NOT_READ, No("the commit exists; only reading HEAD failed, repeat git rev-parse HEAD")),
    (code::LOG_NOT_OPEN, Fix("pass --log <writable file path>")),
    // Команды work и slice.
    (code::TRAILER_NEEDS_VALUE, Fix("pass --trailer \"Key: value\"")),
    (code::TRAILER_KEY_VALUE, Fix("write the trailer as \"Key: value\"")),
    (code::WORK_NOT_IN_PLAN, Fix("cargo dacc work state")),
    (code::WORK_STAGE, Fix("cargo dacc work state")),
    (code::REVISION_NOT_COMMIT, Fix("pass an existing commit as --commit <revision>, or omit the flag to use HEAD")),
    (code::COMMIT_NOT_ANCESTOR, Fix("pass a commit reachable from HEAD as --commit <revision>")),
    (code::COMMIT_NOT_BASED, Derive(not_based)),
    (code::TREE_NOT_READ, No("git cannot read the tree of the commit; the repository is damaged or the revision is wrong")),
    (code::TREE_CHANGED, No("a file changed while the gate ran; repeat work done and leave the files alone until it ends")),
    (code::NO_PROOF, Fix("cargo dacc gate --full")),
    (code::FULL_TIER_FAILED, Derive(gate_step)),
    (code::REASON_REQUIRED, Fix("pass --reason \"<why>\"")),
    (code::PROOF_RED_BEFORE, Derive(red_before)),
    (code::FILE_NOT_READ, Fix("pass the path of an existing readable file")),
    (
        code::DIGEST_FAILED,
        No("the digest reports the log it read; fix the named errors or failed tests, then read the log again"),
    ),
    (
        code::DIGEST_NOT_UNDERSTOOD,
        No("the reader found no recognized structure — not a cargo log, a gate log, a libtest run or a CI log; pass a log in one of those forms"),
    ),
    (code::DIRECTIVES_STALE, Fix("cargo dacc emit all, and name the regenerated file among the commit paths")),
    (code::WORKSPACE_STALE, Fix("cargo dacc emit workspace, and name the regenerated file among the commit paths")),
    (code::WORKSPACE_NOT_READ, No("cargo metadata failed; the reason carries its message")),
    (code::RULES_STALE, Fix("cargo dacc emit rules, and name the regenerated file among the commit paths")),
    (code::RULES_NOT_READ, No("a rule record cannot be read; the reason names the record to repair")),
    (code::RULE_PATH_NO_MEMBER, No("edit the rule record: a known debt path must lie in a workspace member")),
    (code::CHANGELOG_STALE, Fix("cargo dacc emit changelog, and name the regenerated file among the commit paths")),
    (code::CHANGELOG_BLOCK, Always(changelog_block)),
    (code::REGEN_FAILED, Fix("repair the cause the reason names for each step and repeat cargo dacc emit all; the files it wrote before the failure are kept")),
    (code::PACKAGED_MARKER_IN_TREE, Derive(packaged_marker)),
    (code::RULE_SCOPE_EMPTY, Derive(rule_scope_empty)),
    (code::DEBT_OVER_CAPACITY, Fix("discharge debt, or raise debt_capacity as a loosening with Dacc-Loosen")),
    (code::INTAKE_EXPIRED, Fix("decide the intake: set its outcome to BecameWork, DecidedBy, Answered, Noted (an Observation only) or Rejected, or extend its due date as a loosening with a Dacc-Loosen trailer")),
    (code::LEVEL_UNMET, Fix("meet the requirement named in the reason, or lower the level in its level! record as a loosening with a Dacc-Loosen trailer")),
    (code::KIND_UNKNOWN, Fix("cargo dacc help")),
    (code::CONTRACT_UNENFORCED, No("edit the invariant record named in the reason: Enforced status, a live enforced_by anchor and a test anchor")),
    (code::RECORD_NOT_FOUND, Fix("cargo dacc find <text>")),
    (code::PROOF_SUBJECT_REQUIRED, Fix("give the proof a subject: --red-before <bin>::<fn>, --mutation-proof <check> or --anti-vacuum <subject>")),
    (code::PROOF_REPEATED, Fix("state each proof kind once: remove the repeated flag")),
    (code::RED_BEFORE_UNKNOWN, Fix("name the test as --red-before <target>::<path> (lib::tests::f for a unit test of a library, <bin>::f for an integration test), or as the older <file stem>::<fn> (tests::f for src/tests.rs), or by the bare <fn> when it is the only one among the test files the work added or changed")),
    (code::RED_BEFORE_NOT_TEST_FILE, Fix("move the test into a file under tests/, then pass --red-before <bin>::<fn>")),
    (code::RED_BEFORE_GREEN, Fix("write the test first and see it fail on the parent; then pass --red-before <bin>::<fn>")),
    (code::RED_BEFORE_NONE_FOUND, Fix("write the test first in a file under tests/ and see it fail on the parent: in the landing commit or in an earlier commit of the work with its Dacc-Work trailer that adds or changes test files; or name one: --red-before <bin>::<fn>")),
    (code::RED_BEFORE_NOT_RUN, No("the test cannot be run on the parent commit; the reason says why")),
    (code::IMPORT_UNATTESTED, Fix("attest each landing: cargo dacc journal import --work <w-slug> --land <work>[=<commit>]")),
    (code::IMPORT_NO_COMMIT, Fix("attest the commit: cargo dacc journal import --work <w-slug> --land <work>=<commit>")),
    (code::IMPORT_BASIS, Fix("do not attest the basis work of the import; attest the other works")),
    (code::TOOL_VERSION_DRIFT, Fix("the reason says which: install a cargo-dacc not older than the dacc-work the tree pins and of its major, or move the registry onto a release the tool works with, of the tool's major and 1.1 or newer (raise the dacc pin of the registry, then cargo update)")),
    (code::GENERATED_BY_PIN, Fix("raise the pin: move the registry onto the tool's version (the dacc pin of the registry, then cargo update), and run cargo dacc emit all; until then the version the tree pins leads the generated files")),
    (code::SLICE_ID, Fix("pass a slice id of the form s-slug: cargo dacc slice close <s-slug>")),
    (code::SLICE_NO_WORKS, No("a slice with no works cannot close; add works to the plan or close another slice")),
    (code::SLICE_ALREADY_CLOSED, No("the slice is closed for good; take other work")),
    (code::WORK_IN_CLOSED_SLICE, Derive(closed_slice)),
    (code::TOIL_ABOVE_LOCAL, Fix("pass --radius local, or take the origin that fits the work (decision, specification, defect, request, …) when its radius is wider")),
    (code::SLICE_UNFINISHED, Derive(unfinished)),
    (code::OBLIGATION_NOT_REDEEMED, No("add and land a work with WorkOrigin::Obligation that redeems the obligation named in the reason")),
    (code::JOURNAL_NOT_READ, No("the journal file is unreadable; the reason names the file")),
    (code::JOURNAL_NOT_FOLD, Fix("cargo dacc journal void <journal.toml#N>… --reason <text>")),
    (code::JOURNAL_DIRTY, Derive(journal_dirty)),
    (code::PLAN_NOT_READ, No("the plan directory is unreadable; the reason names it")),
    (code::SUBSYSTEM_NOT_READ, No("add taxon: taxon!(Subsystem, …) to the work record named in the reason")),
    (code::NOT_WORK_ID, Fix("pass a work id of the form w-slug; cargo dacc work state lists them")),
    (code::EVENT_NOT_WRITTEN, No("the file system refused the write; the reason names the path")),
    (code::COMMIT_MESSAGE_NOT_WRITTEN, No("the file system refused the write; the reason names the path")),
    (code::NOTHING_TO_IMPORT, No("no planned work has a commit with its trailer; there is nothing to import")),
    (code::WIP_LIMIT, Derive(wip_limit)),
    (code::WORK_CLAIMED, Derive(claimed)),
    (code::CLAIM_NOT_WRITTEN, No("the claim ref cannot be written; the reason carries git's message")),
    (code::CLAIM_CONTENDED, Fix("repeat the command")),
    (code::SNAPSHOT_NOT_WRITTEN, No("git names the cause in the reason; a repository needs a commit at HEAD and a git identity (user.name, user.email) for a snapshot")),
    (code::ADMISSION_DENIED, Fix(EXECUTOR)),
    (code::LANDING_DENIED, Fix(EXECUTOR)),
    (code::LOOSEN_DENIED, Fix(EXECUTOR)),
    (code::UNLANDED_GRANT, Always(unlanded_grant)),
    (code::APPROVED_THROUGH_UNRESOLVED, Fix("set admission_approved_through in dacc.toml to an existing commit of this repository (git rev-parse <commit>); moving it is a loosening landed by a profile holding loosen")),
    (code::ROOT_NOT_LANDED, No("a root commit has no parent whose tree holds the rights in force; land a later commit of the work")),
    (code::REVIEW_MISSING, Fix("add doc/review/<v-slug>.rs (review! with work: crate::work::<w_slug>, reviewer: Reviewer::Profile(crate::admission::<a_slug>), reviewed: Reviewed::Commit(CommitSha::new(\"<sha of the commit the reviewer read>\"))) in a commit before the landing one; the reviewer must satisfy the independence the message names")),
    (code::REVIEW_NOT_INDEPENDENT, Fix("record a review! by a profile that satisfies the independence the message names against the author and the landing executor (Reviewer::Outside never counts), in a commit before the landing one, or land under another profile")),
    (code::REVIEW_OPEN_FINDINGS, Fix("resolve the open findings of the named review: change state: FindingState::Open to FindingState::Resolved { note: … } and commit it before the landing commit")),
    (code::REVIEW_UNBOUND, Fix("record a review! that names the commit the reviewer read: reviewed: Reviewed::Commit(CommitSha::new(\"<sha>\")) (a review without the field, or with Reviewed::Unbound, never counts for a landing); commit it before the landing commit")),
    (code::REVIEW_STALE, Fix("the code changed after the review (or the named commit is gone): commit the code, have the reviewer read it and record a review! whose reviewed: names that commit, in a commit before the landing one; review records, the journal, derived files, a raised doctest_floor in dacc.toml (every other value equal) and the content of the CHANGELOG.md upgrade-notes blocks may differ; a landing already in the journal before decision 80 is closed by review_binding_through in dacc.toml, a boundary a profile holding loosen lands (u-1-1-0-review-binding-through)")),
    (code::REVIEW_NOT_DURABLE, Fix("commit the content of the work, have the review! name that commit (the tree is the same), record the review in a commit after it and land after that: cargo dacc work done <w-slug> -m \"<subject>\" without paths lands a commit that carries only the journal; a review snapshot or git stash create commit is outside the history and cannot be landed; a landing already in the journal before decision 80 is closed by review_binding_through in dacc.toml, a boundary a profile holding loosen lands (u-1-1-0-review-binding-through)")),
    (code::LOOSEN_SIGN_DONE, Fix("use cargo dacc commit and then cargo dacc work land when loosen_requires_signature is set; or commit the loosening on its own, sign that commit (git commit --amend -S) and land the work with cargo dacc work done <w-slug> -m \"<subject>\" without paths: the signature stands on the commit that loosens")),
    (code::LOOSEN_UNSIGNED, Fix("sign the loosening commit the reason names (git commit --amend -S; an earlier commit of the work: git rebase --exec 'git commit --amend --no-edit -S', and the review that named it names the rebased commit) and repeat the landing")),
    (code::NOTHING_TO_TAKE, No("every planned work is finished, claimed or in a closed slice; add works to the plan")),
    (code::VOID_POSITION, Fix("pass a position of the form journal.toml#3")),
    (code::VOID_UNKNOWN_POSITION, Fix("pass a position that exists in the journal: journal.toml#<N>")),
    (code::VOID_NOT_A_REPAIR, No("the fold has no violations; void only repairs a broken fold")),
    (code::VOID_DOES_NOT_REPAIR, No("the named events do not repair the fold; name the events that break it")),
    (code::VOID_NOT_NECESSARY, No("remove the unnecessary positions the reason names from the command")),
    (code::SINCE_INVALID, Fix("pass --since <revision> (a commit in the history of HEAD, for example --since 2f7d917) or --since YYYY-MM-DD (a committer date, for example --since 2026-10-12)")),
    (code::USAGE, Fix("cargo dacc help")),
    (code::UNKNOWN_COMMAND, Fix("cargo dacc help")),
    (code::COMMAND_FAILED, No("the command named no cause; read its stderr")),
    (code::HOOK_FOREIGN, Fix("cargo dacc hooks install --force, or call `cargo dacc hook <name>` from the existing hook")),
    (code::HOOK_NOT_WRITTEN, No("the file system refused the write; the reason names the hook")),
    (code::PUSH_CHECK_REFUSED, No("the lines above name each commit and the problem; fix them and run cargo dacc push-check again")),
    (code::PUSH_REMOTE_UNKNOWN, Fix("cargo dacc push-check <remote>")),
    (code::PUSH_VERDICT_MISSING, Fix("cargo dacc push-check")),
    (code::PUSH_VERDICT_NOT_WRITTEN, No("the file system refused the write of the verdict file in the git directory")),
    // Команда init.
    (code::INIT_CONFIG_EXISTS, No("the project already has dacc.toml; init starts a project and adds nothing to a started one")),
    (code::INIT_REGISTRY_EXISTS, Fix("cargo dacc init --doc <another directory>, or move the existing directory")),
    (code::INIT_AGENTS_EXISTS, Fix("move the text of AGENTS.md to another file (CLAUDE.md), remove AGENTS.md and run cargo dacc init again")),
    (code::INIT_NO_AUTHOR, Fix("git config user.name \"<name>\"")),
    (code::INIT_NO_COMMIT, Fix("git add -A && git commit -m \"initial commit\"")),
    (code::INIT_COMPILER_OLD, No("the reason names the version and the file that pins the compiler of the tree")),
    (code::INIT_COMPILER_NOT_RUN, No("the reason names why rustc does not run; install the toolchain the tree pins")),
    (code::INIT_MANIFEST_FORM, No("the reason names the line to add to the members of the workspace by hand; run init again after")),
    (code::INIT_NOT_WRITTEN, No("the file system refused the write and nothing is left in the tree; the reason names the path")),
    // Проверка сообщения.
    (code::SUBJECT_FORM, Fix("write the subject as [TYPE](scope): summary")),
    (code::TYPE_NOT_IN_SET, Fix("use a TYPE from the set of the commit rules (see AGENTS.md)")),
    (code::SCOPE_NOT_AXIS, Fix("use a subsystem of the taxonomy as the scope")),
    (code::SUBJECT_PERIOD, Fix("remove the final period of the subject")),
    (code::SUBJECT_TOO_LONG, Fix("shorten the subject to the limit of the commit rules")),
    (code::SUBJECT_BLANK_LINE, Fix("put an empty line after the subject")),
    (code::BASIS_TRAILER_MISSING, Fix("add the trailer \"Dacc-Work: <w-slug>\" (or \"Dacc-Slice: <s-slug>\") to the message")),
    (code::TRAILER_FORM_INVALID, Fix("write the trailer as \"Dacc-Work: w-slug\"")),
    (code::WORK_NOT_IN_TREE, Fix("add the work to the plan in this commit, or name an existing one: cargo dacc work state")),
    (code::SLICE_NOT_IN_TREE, Fix("add the slice to the plan in this commit, or name an existing one: cargo dacc work state")),
    (code::DELEGATED_REFUSED, No("the project's message_command refused; its output follows the problem")),
    (code::INQUIRY_LANDS_CODE, Fix("split the commit: put code changes under a work basis, keep inquiry commits to the registry and Markdown")),
    (code::LOOSENING_UNSTATED, Fix("add the trailer \"Dacc-Loosen: <reason>\" to the message")),
    // Команда run.
    (code::RUN_VERB_REFUSED, Fix("cargo dacc run <test|clippy|check|build|doc|nextest> [cargo args]")),
    (code::RUN_ARG_REFUSED, Fix("drop the argument: the runner fixes the message format and takes no --config, -Z, --fix or --open (nextest also no --cargo-message-format, --config-file, --tool-config-file, --archive-file, --binaries-metadata, --cargo-metadata, --debugger or --tracer); arguments for the test binary go after --; the whole digest of a run is cargo dacc digest <log> --full")),
    (code::RUN_NEXTEST_MISSING, Fix("cargo install --locked cargo-nextest")),
    (code::RUN_NO_CARGO_TREE, No("cargo metadata failed in the current directory; the reason carries its message — run inside a cargo tree or pass --manifest-path")),
    (code::RUN_NOT_STARTED, No("the log directory or file cannot be created, or cargo is not on PATH; the reason names which")),
    (code::RUN_FAILED, No("the digest above names the errors or failed tests; the log at source: holds the full output")),
    // Команда sweep.
    (code::SWEEP_OFF, Fix("set sweep_keep_days = \"<days>\" in dacc.toml (a number of days above zero); without the key the sweep is off")),
    (code::SWEEP_REFUSED, No("the reason names the directory and why it is refused; a build directory is a real directory with a profile inside the repository, never a link, the filesystem root, the home directory or the repository root")),
    // Калитка.
    (code::STEP_FAILED, Derive(gate_step)),
    (code::JOURNAL_EXECUTOR, Fix("land the work with cargo dacc work land or work done under a declared profile (dacc.executor or DACC_EXECUTOR) that has doc/admission/<profile>.rs in the commit before")),
    (code::BOOTSTRAP_UNJUSTIFIED, No("a bootstrap landing is possible once: the landed commit sets admission_approved_through in dacc.toml and no commit of its parent's history ever had that key; land the work again without the mark by a profile that holds the rights in the commit before it")),
    (code::HISTORY_EVIDENCE, Fix(HISTORY_FIX)),
    (code::START_ERROR, No("the gate cannot start; the reason names the missing file or tool")),
];

/// Запись таблицы для кода.
pub(crate) fn lookup(code: &str) -> Option<&'static Hint> {
    TABLE
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, hint)| hint)
}

/// Исправление для отказа: готовая строка после `fix:` или `None`.
pub(crate) fn fix(code: &str, reason: &str) -> Option<String> {
    let hint = lookup(code)?;
    // Отказ нашла калитка в журнале, дописанном мимо команды: профиль и проверку
    // исправляет не флаг команды, а приземление, записанное самой командой.
    if reason.contains(crate::land_rights::RECHECK_STEP) {
        let history = [code::REVIEW_STALE, code::REVIEW_NOT_DURABLE].contains(&code);
        return Some(if history {
            format!("{RECHECKED_FIX}{HISTORY_BOUNDARY}")
        } else {
            RECHECKED_FIX.to_owned()
        });
    }
    match hint {
        Fix(text) => Some((*text).to_owned()),
        Derive(derive) => derive(reason),
        Always(derive) => Some(derive(reason)),
        No(_) => None,
    }
}

/// Слово после `marker` до пробела или знака конца.
fn word_after<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let rest = &text[text.find(marker)? + marker.len()..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':')
        .unwrap_or(rest.len());
    Some(&rest[..end]).filter(|word| !word.is_empty())
}

/// Исправление негодной настройки: при переименовании — новый ключ из причины.
fn config_key(reason: &str) -> String {
    if let Some(new) = reason
        .split_once("renamed to `")
        .and_then(|(_, rest)| rest.split_once('`'))
        .map(|(new, _)| new)
    {
        return format!("in dacc.toml rename the key to `{new}`, keeping its value");
    }
    "edit dacc.toml: remove the key the reason names, or correct its value".to_owned()
}

fn flag_value(reason: &str) -> Option<String> {
    let flag = reason
        .split_whitespace()
        .next()
        .filter(|w| w.starts_with('-'))?;
    Some(format!("give the flag a value: {flag} <value>"))
}

fn not_based(reason: &str) -> Option<String> {
    let start = reason.find('`')? + 1;
    let trailer = &reason[start..start + reason[start..].find('`')?];
    Some(format!(
        "commit the work with the trailer \"{trailer}\": cargo dacc commit -F <message-file> -- <paths>"
    ))
}

fn red_before(reason: &str) -> Option<String> {
    let work = word_after(reason, "work ")?;
    Some(format!("cargo dacc work land {work} {PROOF_FORM}"))
}

fn unfinished(reason: &str) -> Option<String> {
    let work = word_after(reason, "is not closed: ")?;
    Some(format!("cargo dacc work land {work}"))
}

fn wip_limit(reason: &str) -> Option<String> {
    let work = word_after(reason, " reached: ")?;
    Some(format!("cargo dacc work land {work}"))
}

fn claimed(reason: &str) -> Option<String> {
    let owner = reason.split_once("claimed by the worktree ")?.1.trim();
    Some(format!("continue in the owning worktree: cd {owner}"))
}

/// Конец причины `unlanded-grant`, когда `admission_approved_through` не задан ни в дереве, ни в
/// истории и ни одна запись допуска не выдаёт loosen: границы одобренной истории нет, выдачу
/// приземлять некому, а начальное приземление ещё возможно. Причину дописывает место отказа
/// (`access::admission`); совет различает её по этому тексту.
pub(crate) const NO_BOUNDARY: &str =
    "dacc.toml has never set admission_approved_through and no admission record grants loosen";

/// Конец причины `unlanded-grant`, когда работа коммита уже приземлена: приземлять её второй раз
/// нечем, и ни `work land`, ни `work land --commit` до коммита не дотянется. Причину дописывает
/// место отказа (`access::admission`); совет различает её по этому тексту и не называет команду,
/// которая не пройдёт.
pub(crate) const WORK_LANDED: &str = "is already landed, so no landing of it reaches this commit";

/// Начальное приземление: запись `u-1-0-0-admission-approved-through` описывает, как задать
/// границу и приземлить работу ей. `subject` называет, что приземляется. Одна строка для совета
/// `unlanded-grant` и для `next:` после коммита работы.
pub(crate) fn initial_landing(subject: &str) -> String {
    format!(
        "cargo dacc show u-1-0-0-admission-approved-through  # no boundary of approved grants is set and nobody holds loosen: land {subject} by the initial landing, which sets it"
    )
}

/// Работа невыполненной выдачи прав из текста причины: «commit … of work w-x». Без границы в
/// дереве приземлять выдачу нечем, и совет — начальное приземление, а не профиль с loosen.
fn unlanded_grant(reason: &str) -> String {
    if reason.contains(NO_BOUNDARY) {
        return initial_landing("one work");
    }
    let work = word_after(reason, " of work ").unwrap_or("<w-slug>");
    if reason.contains(WORK_LANDED) {
        // Работа приземляется один раз. Остаётся перенос границы, который приземляет другая
        // работа держателем loosen: он одобряет все выдачи до себя.
        return format!(
            "work {work} is landed once and no landing of it reaches this commit: revert the commit before it is shared, or let a profile holding loosen land a move of admission_approved_through to a commit at or after it (cargo dacc work land <w-slug> --commit <move>; the move approves every grant up to it, so read what it covers)"
        );
    }
    if let Some(merge) = word_after(reason, "unlanded grant: merge commit ") {
        // Приземление работы судит и покрывает её слияния до приземления; без трейлера слияние
        // чужое для любой работы, и его надо переделать.
        if work == "<w-slug>" {
            return format!(
                "merge commit {merge} has no Dacc-Work trailer and no landing of a work reaches it: redo the merge with a trailer, then land it with work land <w-slug> --commit <merge> under a profile holding loosen, or revert the grant"
            );
        }
        return format!(
            "land the merge: cargo dacc work land {work} --commit {merge} under a profile holding loosen (the landing judges the merge for the loosen right and covers it), or revert the grant"
        );
    }
    if reason.contains("widens admission_approved_through") {
        // Перенос границы касается всех профилей, и приземлить его можно по имени коммита: он
        // судится правами своего родителя, даже если настройка родителя не разбирается.
        let commit = word_after(reason, "unlanded grant: commit ").unwrap_or("<commit>");
        return format!(
            "land the move itself: cargo dacc work land {work} --commit {commit} under a profile holding loosen (a move of the boundary concerns every profile), or revert the move"
        );
    }
    format!("land {work} with a profile holding loosen, or revert the grant")
}

/// Совет отказа «нет путей»: `commit` и `work done` называют разные команды. Причину `work done`
/// начинает `work done <w-slug>:`, по ней совет находит команду и работу.
fn no_paths(reason: &str) -> String {
    let Some(work) = word_after(reason, "work done ") else {
        return "list the paths after --: cargo dacc commit -m \"<subject>\" -m \"Dacc-Work: <w-slug>\" -- <paths>".to_owned();
    };
    format!(
        "commit the content of the work with the trailer Dacc-Work: {work} (cargo dacc commit -m \"<subject>\" -m \"Dacc-Work: {work}\" -- <paths>), then cargo dacc work done {work} -m \"<subject>\" lands it without paths; or list the paths after --: cargo dacc work done {work} -m \"<subject>\" -- <paths>"
    )
}

/// Работа в закрытом срезе: срез называет причина «slice s-x is closed by event …».
fn closed_slice(reason: &str) -> Option<String> {
    let slice = word_after(reason, "slice ")?;
    Some(format!(
        "add a new slice record next to {slice} (cargo dacc show {slice} shows the form of one), then repeat work new with --slice <the new s-slug>"
    ))
}

/// `git checkout -- <журнал>` из текста причины: команда стоит в обратных кавычках.
fn journal_dirty(reason: &str) -> Option<String> {
    let start = reason.find("`git checkout -- ")? + 1;
    let command = &reason[start..start + reason[start..].find('`')?];
    Some(command.to_owned())
}

/// Число из отказа «атак прошло больше точного пола»: `set doctest_floor = "N"`.
/// Только отказ «выше пола»: «ниже пола» числа для записи не несёт. Это же число
/// берёт коммит, поднимая пол сам (модуль `regen`).
pub(crate) fn exact_floor(reason: &str) -> Option<usize> {
    const MARK: &str = "set doctest_floor = \"";
    if !reason.contains("above the exact floor") {
        return None;
    }
    let rest = &reason[reason.find(MARK)? + MARK.len()..];
    rest[..rest.find('"')?].parse().ok()
}

/// Путь маркера пакета из отказа «rules: <путь> is in the source tree …».
fn packaged_marker(reason: &str) -> Option<String> {
    let path = word_after(reason, "rules: ")?;
    Some(format!(
        "remove {path}: it marks a packaged crate and switches check_crate!() off"
    ))
}

/// Исправление отказа о пустом охвате: правило и охват берутся из текста «rules: the scope <шаблоны>
/// of the rule <правило> matches no file …» (у правила с членами — «the members <имена> and the scope
/// <шаблоны>»). Мёртвый шаблон («the scope pattern», «the exclusion», «the test path») правило не
/// снимает: исправление повторяет, что именно он не выбирает («the rule scans», «the scope selects»,
/// «the crate has»), и советует поправить или убрать шаблон. Когда нарушений несколько, текст их не
/// называет, и исправление отсылает к перечню выше.
fn rule_scope_empty(reason: &str) -> Option<String> {
    const PREFIX: &str = "rules: the ";
    const RULE: &str = " of the rule ";
    const NO_FILE: &str = " matches no file ";
    const PATTERNS: [&str; 3] = ["the scope pattern ", "the exclusion ", "the test path "];
    const GENERAL: &str =
        "correct each scope, pattern or test path the list above names, or remove it";
    let Some(start) = reason.find(PREFIX) else {
        return Some(GENERAL.to_owned());
    };
    let after = &reason[start + "rules: ".len()..];
    let Some((reach, _)) = after.split_once(RULE) else {
        return Some(GENERAL.to_owned());
    };
    let rule = word_after(after, RULE)?;
    if PATTERNS.iter().any(|kind| reach.starts_with(kind)) {
        let (_, tail) = after.split_once(NO_FILE)?;
        let target = tail.split(" in any member").next()?;
        return Some(format!(
            "{reach} of {rule} matches no file {target}: correct the pattern or remove it"
        ));
    }
    Some(format!(
        "{reach} of {rule} matches no file: correct it or remove the rule"
    ))
}

/// Исправление отказа о блоке заметок: выпуск без блока называется в тексте
/// «CHANGELOG.md has no block for <версия>»; сломанные метки — общий совет.
fn changelog_block(reason: &str) -> String {
    let Some(version) = word_after(reason, "no block for ") else {
        return "repair the marker lines of CHANGELOG.md: each `<!-- dacc:upgrade-notes <version> -->` is closed by `<!-- /dacc:upgrade-notes -->`, one block per version".to_owned();
    };
    format!(
        "add the release section of {version} to CHANGELOG.md with the lines `<!-- dacc:upgrade-notes {version} -->` and `<!-- /dacc:upgrade-notes -->`, then run cargo dacc emit changelog"
    )
}

/// Исправление шага калитки по тексту отказа: пол атак, порождаемый файл,
/// форматирование. Чужой шаг (clippy, тесты) механического исправления не имеет.
fn gate_step(reason: &str) -> Option<String> {
    if let Some(floor) = exact_floor(reason) {
        return Some(format!(
            "set doctest_floor = \"{floor}\" in {}",
            crate::layout::CONFIG
        ));
    }
    if let Some(command) = word_after(reason, "run cargo dacc emit ") {
        return Some(format!("cargo dacc emit {command}{NAME_THE_FILE}"));
    }
    reason
        .contains("cargo fmt --check")
        .then(|| "cargo fmt".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Каждый код реестра имеет запись в таблице, и лишних записей нет: код без
    /// подсказки — это отказ без ответа агенту «что делать».
    #[test]
    fn table_covers_every_code() {
        let table: BTreeSet<&str> = TABLE.iter().map(|(code, _)| *code).collect();
        assert_eq!(table.len(), TABLE.len(), "a code has two hints");
        for (code, _) in code::ALL {
            assert!(table.contains(code), "code {code} has no hint entry");
        }
        for code in &table {
            assert!(
                code::ALL.iter().any(|(known, _)| known == code),
                "{code} is not a code"
            );
        }
    }

    /// Запись без исправления называет причину, запись с исправлением — не пуста.
    #[test]
    fn entries_are_never_empty() {
        for (code, hint) in TABLE {
            match hint {
                Fix(text) | No(text) => assert!(text.trim().len() > 10, "{code}"),
                Derive(_) | Always(_) => {}
            }
        }
    }

    /// Отказ, найденный калиткой в журнале, получает исправление журнала, а не
    /// профиля команды; тот же код от команды — прежнее исправление.
    #[test]
    fn a_gate_recheck_refusal_points_at_the_journal() {
        let command = fix(code::LANDING_DENIED, "work w-a is not landed").expect("fix");
        assert!(command.starts_with("git config dacc.executor"), "{command}");
        let gate = fix(
            code::LANDING_DENIED,
            "journal landing recheck: journal.toml#7: work w-a is not landed",
        )
        .expect("fix");
        assert!(
            gate.starts_with("remove the hand-written landed event"),
            "{gate}"
        );
    }

    /// Отказ привязки ревью, найденный калиткой в журнале, называет границу истории:
    /// приземление по снимку не дописано руками, и совет о переписанном событии вёл бы
    /// не туда. Другие коды пересмотра границу не называют.
    #[test]
    fn a_recheck_of_a_review_binding_names_the_history_boundary() {
        let reason = "journal landing recheck: journal.toml#7: work w-a reads commit abc1234";
        for code in [code::REVIEW_STALE, code::REVIEW_NOT_DURABLE] {
            let gate = fix(code, reason).expect("fix");
            assert!(gate.starts_with("remove the hand-written"), "{gate}");
            assert!(gate.contains("review_binding_through"), "{gate}");
        }
        let other = fix(code::LANDING_DENIED, reason).expect("fix");
        assert!(!other.contains("review_binding_through"), "{other}");
        let command = fix(code::REVIEW_STALE, "work w-a reads commit abc1234").expect("fix");
        assert!(!command.starts_with("remove the hand-written"), "{command}");
    }

    /// Совет об устаревшем порождённом файле называет и его включение в пути
    /// коммита, в таблице и в шаге калитки одинаково.
    #[test]
    fn stale_derived_advice_names_the_file_among_the_paths() {
        for (code, command) in [
            (code::DIRECTIVES_STALE, "all"),
            (code::WORKSPACE_STALE, "workspace"),
            (code::RULES_STALE, "rules"),
            (code::CHANGELOG_STALE, "changelog"),
        ] {
            let expected = format!(
                "cargo dacc emit {command}, and name the regenerated file among the commit paths"
            );
            assert_eq!(fix(code, "").as_deref(), Some(expected.as_str()), "{code}");
            let reason = format!("GATE FAIL: x is stale — run cargo dacc emit {command} [{code}]");
            assert_eq!(
                fix(code::FULL_TIER_FAILED, &reason).as_deref(),
                Some(expected.as_str()),
                "{code}"
            );
        }
    }

    #[test]
    fn derived_fixes_read_the_reason() {
        let fix = |code: Code, reason: &str| fix(code, reason);
        assert_eq!(
            fix(code::STEP_FAILED, "attacks passed 4 above the exact floor 3 — update the floor: set doctest_floor = \"4\" in dacc.toml").as_deref(),
            Some("set doctest_floor = \"4\" in dacc.toml")
        );
        assert_eq!(
            fix(
                code::STEP_FAILED,
                "attacks passed 2 at floor 3 — attacks were not run or were removed"
            ),
            None
        );
        assert_eq!(
            fix(code::STEP_FAILED, "cargo fmt --check (code 1)").as_deref(),
            Some("cargo fmt")
        );
        assert_eq!(
            fix(code::FULL_TIER_FAILED, "the full gate tier did not pass on commit abc: GATE FAIL: directives: AGENTS.md is stale — run cargo dacc emit all [step-failed]").as_deref(),
            Some("cargo dacc emit all, and name the regenerated file among the commit paths")
        );
        assert_eq!(
            fix(
                code::PROOF_RED_BEFORE,
                "work w-fix is a defect fix or an irreversible change"
            )
            .as_deref(),
            Some("cargo dacc work land w-fix --red-before <bin>::<fn>")
        );
        assert_eq!(
            fix(code::JOURNAL_DIRTY, "journal doc/journal.toml has uncommitted changes; restore it with `git checkout -- doc/journal.toml` or commit it").as_deref(),
            Some("git checkout -- doc/journal.toml")
        );
        assert_eq!(
            fix(
                code::WORK_CLAIMED,
                "work w-a is claimed by the worktree /tmp/other"
            )
            .as_deref(),
            Some("continue in the owning worktree: cd /tmp/other")
        );
        assert_eq!(
            fix(
                code::UNLANDED_GRANT,
                "unlanded grant: commit abc of work w-grant widens admission a-x: loosen granted (doc/admission/a-x.rs)"
            )
            .as_deref(),
            Some("land w-grant with a profile holding loosen, or revert the grant")
        );
        // Слияние судит и покрывает приземление своей работы.
        assert_eq!(
            fix(
                code::UNLANDED_GRANT,
                "unlanded grant: merge commit abc123 of work w-grant widens admission a-x: loosen granted (doc/admission/a-x.rs)"
            )
            .as_deref(),
            Some("land the merge: cargo dacc work land w-grant --commit abc123 under a profile holding loosen (the landing judges the merge for the loosen right and covers it), or revert the grant")
        );
        // Работа приземлена: совет не называет её приземление, оно не пройдёт.
        let landed = fix(
            code::UNLANDED_GRANT,
            &format!("unlanded grant: merge commit abc123 of work w-grant widens admission a-x: loosen granted (doc/admission/a-x.rs): the rights it grants are not in force until a profile holding the right lands it; work w-grant {WORK_LANDED}")
        )
        .expect("совет");
        assert!(
            landed.starts_with("work w-grant is landed once"),
            "{landed}"
        );
        assert!(!landed.contains("work land w-grant"), "{landed}");
        assert!(fix(
            code::UNLANDED_GRANT,
            "unlanded grant: merge commit abc123 of work <w-slug> widens admission a-x: loosen granted (doc/admission/a-x.rs)"
        )
        .is_some_and(|text| text.starts_with("merge commit abc123 has no Dacc-Work trailer")));
        // Перенос границы приземляется по имени коммита.
        assert_eq!(
            fix(
                code::UNLANDED_GRANT,
                "unlanded grant: commit abc123 of work w-grant widens admission_approved_through moved (none → def456): the rights it grants are not in force until a profile holding the right lands it"
            )
            .as_deref(),
            Some("land the move itself: cargo dacc work land w-grant --commit abc123 under a profile holding loosen (a move of the boundary concerns every profile), or revert the move")
        );
        // Дерево без границы: совет — начальное приземление, а не профиль с loosen.
        assert_eq!(
            fix(
                code::UNLANDED_GRANT,
                &format!("unlanded grant: commit abc of work w-grant widens admission a-x: loosen granted (doc/admission/a-x.rs): the rights it grants are not in force until a profile holding the right lands it; {NO_BOUNDARY}")
            )
            .as_deref(),
            Some("cargo dacc show u-1-0-0-admission-approved-through  # no boundary of approved grants is set and nobody holds loosen: land one work by the initial landing, which sets it")
        );
        assert_eq!(
            fix(code::WIP_LIMIT, "the verification capacity 1 is reached: w-a, w-b is in flight; land or drop a work first").as_deref(),
            Some("cargo dacc work land w-a")
        );
        assert_eq!(
            fix(
                code::SLICE_UNFINISHED,
                "slice s-1 is not closed: w-2, w-3 not finished"
            )
            .as_deref(),
            Some("cargo dacc work land w-2")
        );
    }

    /// `no-paths-listed` у `work done` называет коммит содержимого и `work done` без путей; у `commit`
    /// и у причины без названия команды совет прежний, про `commit`.
    #[test]
    fn the_no_paths_advice_follows_the_command() {
        assert_eq!(
            fix(
                code::NO_PATHS_LISTED,
                "work done w-x: no paths listed and no modified tracked files to commit by default, and no commit of the work carries content (the journal and the plan records do not): there is nothing to land"
            )
            .as_deref(),
            Some("commit the content of the work with the trailer Dacc-Work: w-x (cargo dacc commit -m \"<subject>\" -m \"Dacc-Work: w-x\" -- <paths>), then cargo dacc work done w-x -m \"<subject>\" lands it without paths; or list the paths after --: cargo dacc work done w-x -m \"<subject>\" -- <paths>")
        );
        assert_eq!(
            fix(
                code::NO_PATHS_LISTED,
                "no paths listed and no modified tracked files to commit by default"
            )
            .as_deref(),
            Some("list the paths after --: cargo dacc commit -m \"<subject>\" -m \"Dacc-Work: <w-slug>\" -- <paths>")
        );
    }

    /// Работа в закрытом срезе: совет называет срез из причины.
    #[test]
    fn the_closed_slice_advice_names_the_slice() {
        assert_eq!(
            fix(
                code::WORK_IN_CLOSED_SLICE,
                "slice s-old is closed by event journal.toml#9: a closed slice takes no new work"
            )
            .as_deref(),
            Some("add a new slice record next to s-old (cargo dacc show s-old shows the form of one), then repeat work new with --slice <the new s-slug>")
        );
    }

    /// Отказ о пустой области называет правило и шаблоны; когда нарушений несколько, исправление
    /// отсылает к перечню.
    #[test]
    fn an_empty_scope_fix_names_the_rule_and_the_globs() {
        assert_eq!(
            fix(
                code::RULE_SCOPE_EMPTY,
                "rules: the scope `src/qeury/**`, `!src/gen/**` of the rule r-env matches no file the rule scans in any member"
            )
            .as_deref(),
            Some("the scope `src/qeury/**`, `!src/gen/**` of r-env matches no file: correct it or remove the rule")
        );
        assert_eq!(
            fix(
                code::RULE_SCOPE_EMPTY,
                "rules: 3 violations in the tree, among them a rule scope that matches no file — see the list above"
            )
            .as_deref(),
            Some("correct each scope, pattern or test path the list above names, or remove it")
        );
    }

    /// Мёртвый шаблон называет, что он не выбирает, и не советует снять правило: исключение не
    /// «не выбирает файл», а ничего не исключает, тестовый путь не называет файла крейта.
    #[test]
    fn a_dead_pattern_fix_names_what_it_selects_and_keeps_the_rule() {
        for (reach, target, expected) in [
            (
                "the scope pattern `src/ghost/**`",
                "the rule scans",
                "the scope pattern `src/ghost/**` of r-env matches no file the rule scans: correct the pattern or remove it",
            ),
            (
                "the exclusion `!benches/**`",
                "the scope selects",
                "the exclusion `!benches/**` of r-env matches no file the scope selects: correct the pattern or remove it",
            ),
            (
                "the test path `tests_*.rs`",
                "the crate has",
                "the test path `tests_*.rs` of r-env matches no file the crate has: correct the pattern or remove it",
            ),
        ] {
            let reason =
                format!("rules: {reach} of the rule r-env matches no file {target} in any member");
            assert_eq!(fix(code::RULE_SCOPE_EMPTY, &reason).as_deref(), Some(expected));
        }
    }
}
