//! Таблица команд (ADR-2026-064, работа w-json-everywhere): имя, аргументы,
//! мутирование, класс стоимости, назначение и исполнитель — в одном месте.
//! Разбор в `main`, человеческая справка `USAGE` и `help --format json`
//! читают эту таблицу, поэтому новая команда не может попасть в одно и
//! отсутствовать в другом.

use crate::{
    access, format, gate, hooks, init, journal, message, metrics, outcome, push_check,
    review_snapshot, work,
};
use std::ffi::OsString;

/// Класс стоимости: что команда делает с деревом в худшем случае.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Cost {
    /// Постоянная работа, реестр не читается.
    Instant,
    /// Читает реестр, журнал или историю git; секунды.
    Registry,
    /// Создаёт коммит git вместе с установленными хуками (ярус коммита калитки).
    Commit,
    /// Собирает и проверяет дерево: калитка, минуты.
    Gate,
}

impl Cost {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Cost::Instant => "instant",
            Cost::Registry => "registry",
            Cost::Commit => "commit",
            Cost::Gate => "gate",
        }
    }
}

/// Что отвечает команда в машинном формате.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Answer {
    /// Ответ данных: свой объект; отказ — `dacc-error`.
    Data,
    /// Исход: последняя строка — `dacc-outcome`.
    Outcome,
}

impl Answer {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Answer::Data => "data",
            Answer::Outcome => "outcome",
        }
    }
}

/// Строка таблицы.
pub(crate) struct Command {
    pub(crate) name: &'static str,
    /// Аргументы после имени, как их печатает справка.
    pub(crate) usage: &'static str,
    /// Команда записывает файлы, коммиты или ссылки.
    pub(crate) mutating: bool,
    pub(crate) cost: Cost,
    pub(crate) purpose: &'static str,
    pub(crate) answer: Answer,
    /// Подкоманды, которые входят в поле `command` исхода: `work land`.
    pub(crate) subcommands: &'static [&'static str],
    pub(crate) run: fn(&[OsString]) -> u8,
}

impl Command {
    /// Имя и аргументы одной строкой: `map [--format json|xml]`.
    pub(crate) fn usage_line(&self) -> String {
        format!("{} {}", self.name, self.usage)
            .trim_end()
            .to_owned()
    }
}

const fn command(
    name: &'static str,
    usage: &'static str,
    mutating: bool,
    cost: Cost,
    purpose: &'static str,
    run: fn(&[OsString]) -> u8,
) -> Command {
    Command {
        name,
        usage,
        mutating,
        cost,
        purpose,
        answer: Answer::Data,
        subcommands: &[],
        run,
    }
}

/// Команда, чей машинный ответ — исход, с подкомандами в имени исхода.
const fn outcome_of(command: &Command, subcommands: &'static [&'static str]) -> Command {
    Command {
        answer: Answer::Outcome,
        subcommands,
        ..*command
    }
}

/// Все команды. Порядок — порядок справки.
pub(crate) const COMMANDS: &[Command] = &[
    outcome_of(
        &command(
            "commit",
            "(-F <message-file> | -m <text>…) [--log <file>] [--timeout <seconds>] [--no-regen] [--commit-tier] [--format json] [-- <paths…>]",
            true,
            Cost::Commit,
            "commit the listed paths (default: changed tracked files; untracked only when named) under the message rules and the hooks",
            crate::commit::run,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "msg-check",
            "[--form-only] <message> | --range <range> [--format json]",
            false,
            Cost::Registry,
            "check a commit message, or every message of a range, against the rules",
            message::run,
        ),
        &[],
    ),
    command(
        "map",
        "[--format json|xml]",
        false,
        Cost::Registry,
        "the registry map: thrusts, slices, works with journal states, counters",
        access::run_map,
    ),
    command(
        "where",
        "--file <path> [--full] [--format json|xml]",
        false,
        Cost::Registry,
        "one place in code: its markup, the documents citing it, the related works; the answer is capped at 8 KB, a cut answer says shown X of Y, --full lifts the cap",
        access::run_where,
    ),
    outcome_of(
        &command(
            "emit",
            "all|workspace|rules|changelog [--check] [--format json]",
            true,
            Cost::Registry,
            "all regenerates everything generated — AGENTS.md, doc/workspace.tsv, the rule projections, the upgrade notes of CHANGELOG.md — and runs regen_command, naming each changed file and the number unchanged, and refuses when a step fails; workspace, rules and changelog write one of them; --check only compares, every file at once for all, and never runs regen_command",
            access::run_emit,
        ),
        &["all", "workspace", "rules", "changelog"],
    ),
    command(
        "ls",
        "<kind> [--status <status>] [--format json]",
        false,
        Cost::Registry,
        "one registry directory with the status of every record: the outcome of an intake, the rules entry of a component, the debt of a rule",
        access::run_ls,
    ),
    command(
        "show",
        "<id> [--full] [--format json]",
        false,
        Cost::Registry,
        "one registry record; an intake, a component, a third-party dependency and a rule also by their fields; the answer is capped at 8 KB, a long record is cut at a line and says how many lines it dropped, --full lifts the cap",
        access::run_show,
    ),
    command(
        "refs",
        "<id> [--full] [--format json]",
        false,
        Cost::Registry,
        "the links of a record and the records linking to it, with the member and rules of a component; the answer is capped at 8 KB, a cut answer says shown X of Y, --full lifts the cap",
        access::run_refs,
    ),
    command(
        "find",
        "<text> [--full] [--format json]",
        false,
        Cost::Registry,
        "search identifiers, titles and texts of the registry; the answer is capped at 8 KB, a cut answer says shown X of Y and asks for a narrower query, --full lifts the cap",
        access::run_find,
    ),
    command(
        "brief",
        "[--full] [--format json]",
        false,
        Cost::Registry,
        "the standing summary: thrusts, open slices and works; the answer is capped at 8 KB, a cut answer says shown X of Y, --full lifts the cap",
        access::run_brief,
    ),
    command(
        "state",
        "[--format json]",
        false,
        Cost::Registry,
        "what changes in a day: today's events and the work in flight, capped at 2 KB",
        access::run_state,
    ),
    command(
        "status",
        "[--format json]",
        false,
        Cost::Registry,
        "where you are in one call: works in flight, stale files, rule violations, the next command",
        access::run_status,
    ),
    command(
        "board",
        "[--format json]",
        false,
        Cost::Registry,
        "what is in work right now",
        access::run_board,
    ),
    command(
        "drift",
        "[--format json]",
        false,
        Cost::Registry,
        "where the documents diverge from the code",
        access::run_drift,
    ),
    command(
        "conformance",
        "[--format json]",
        false,
        Cost::Registry,
        "the conformance counter by subsystem",
        access::run_conformance,
    ),
    command(
        "survey",
        "[--emit <path>] [--format json]",
        true,
        Cost::Registry,
        "survey the project: crates, rules and gate steps by subject; --emit writes the report",
        access::run_survey,
    ),
    command(
        "help",
        "[--format json]",
        false,
        Cost::Instant,
        "this table: every command with usage, cost class and mutation",
        access::run_help,
    ),
    command(
        "version",
        "[--format json]",
        false,
        Cost::Instant,
        "the version of the tool and, in a tree that pins dacc-work, the pinned version and how it relates to the tool (the same, older with the generated files following the pin, or the refusal of the check with its text); the exit code is 0 even when the check refuses, and it works outside a repository; --version is a synonym as the first word",
        access::run_version,
    ),
    outcome_of(
        &command(
            "gate",
            "[--repo <directory>] [--journal-only] [--full | --nightly] [--records-tier | --commit-tier] [--base <revision>] [--at <revision>] [--format json] [<tree>]",
            false,
            Cost::Gate,
            "run the gate steps on a tree and answer with the structured verdict; --nightly runs only the nightly extra steps of dacc.toml",
            gate::run,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "rules",
            "[--format json]",
            false,
            Cost::Registry,
            "judge the shape rules of every workspace member as the gate step rules does, without building: the full list of violations by member, exit 1 with a code on any violation or on a stale snapshot or projection; graph measures are judged when the registry compiles, not here",
            access::run_rules,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "digest",
            "<file|directory> [--full] [--format json]",
            false,
            Cost::Instant,
            "read an existing cargo log — a saved --message-format=json or --message-format=short run, the output of cargo test or cargo nextest run, a gate step log, a CI log — and answer with the structural digest: each distinct error once with its code, primary span and head, repeats of the same code and text by count with their places (×N, at the first three different places, +K more; --full names every place and JSON gives a record per place) and derivatives by count, failed tests by name with the panic place (a nextest outcome without a panic, such as TIMEOUT or SIGKILL, by its cause), passed by count (skipped for nextest, ignored for libtest), and no word about tests when the log names none; nothing is run; the answer is capped at 8 KB: errors come before failed tests, failed tests before warnings, a cut answer says shown X of Y with the exact counts of errors and failed tests, an answer that names fewer places than a message repeats says so before the verdict, and --full lifts the cap; the source line and the suppressed count are always named; exit 1 when the log names errors or failed tests, exit 2 when a non-empty log holds no recognized structure (digest-not-understood)",
            access::run_digest,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "run",
            "<test|clippy|check|build|doc|nextest> [cargo args] [--format json]",
            false,
            Cost::Gate,
            "run cargo once, without a shell, with --message-format=json right after the verb (the verb nextest is cargo nextest run --cargo-message-format=json, and only run; without cargo-nextest installed it is refused with run-nextest-missing, exit 2): the full output goes to a log in the build directory (dacc-run/, twenty kept) whose path is printed first (on stderr with --format json), the answer is the digest of the gate's failure display (capped at 8 KB as the digest command is; the rest is cargo dacc digest <log> --full) and the log path, and a test run (test or nextest) that ran no test says so (no test ran); the verdict RUN OK or RUN FAILED follows cargo's own exit code (0, 1 on failure or a signal), exit 2 refuses a verb outside the closed list and the arguments --config, -Z, --message-format, --fix, --open and --full (the log is kept whole: cargo dacc digest <log> --full) before the first -- (for nextest also --cargo-message-format, --config-file, --tool-config-file, --archive-file, --binaries-metadata, --cargo-metadata, --debugger and --tracer); arguments after -- reach the test binary as they are; works in any cargo tree, writes nothing to the registry or the journal, and is no proof for a landing; (from 1.2.0) after the build it appends the hashes cargo named to the usage journal of the build directory and, with the key sweep_keep_days in dacc.toml, sweeps that directory at most once an hour — the directory of the project the run builds, by the window of the dacc.toml of the current tree; a failure of the sweep is a line on stderr and changes neither the verdict nor the exit code",
            access::run_run,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "sweep",
            "[--dry-run] [--format json]",
            true,
            Cost::Registry,
            "sweep the build directories of the project now by the usage journal dacc keeps from the JSON of its own builds (the gate steps and cargo dacc run): remove the entries of each profile (.fingerprint, deps, build, examples; incremental by time) whose hash was not used within sweep_keep_days days, never a link, a directory that is the filesystem root, the home directory or the repository root, or a profile whose cargo lock is held, and (from 1.2.0) a directory in which another dacc run is building now (skipped, dacc build in progress); --dry-run only lists what would go; without the key sweep_keep_days in dacc.toml the sweep is off (sweep-off, exit 2); exit 1 when a directory is refused",
            access::run_sweep,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "push-check",
            "[<remote>] [--tip <rev>] [--format json]",
            true,
            Cost::Gate,
            "before a push: check the commits to push (messages, journal landings, external names, cargo-deny on the tip) and record a verdict per sha; the pre-push hook only looks for the verdicts",
            push_check::run,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "hook",
            "pre-commit | commit-msg <message> | pre-push <remote> <url>",
            false,
            Cost::Gate,
            "the git hooks: pre-commit runs the commit tier of the gate",
            hooks::run,
        ),
        &["pre-commit", "commit-msg", "pre-push"],
    ),
    outcome_of(
        &command(
            "hooks",
            "install [--force] [--format json]",
            true,
            Cost::Instant,
            "write the git hooks of the repository and point core.hooksPath at them",
            hooks::install,
        ),
        &["install"],
    ),
    outcome_of(
        &command(
            "work",
            "start <w-slug> | new <w-slug> --slice … --origin … | next | land <w-slug> [--commit <revision>] [--red-before <bin>::<fn>; omitted: found among the tests the commit adds or changes and runs red on the parent] [--mutation-proof <subject>] [--anti-vacuum <subject>] | done <w-slug> (-m <text>… | -F <file>) [--red-before <bin>::<fn>; omitted: found as for land] [--mutation-proof <subject>] [--anti-vacuum <subject>] [--no-regen] [-- <paths>] | drop <w-slug> --reason <reason> | state [<w-slug>] [--format json]",
            true,
            Cost::Gate,
            "the work ritual: admit, land (full gate tier; executor from DACC_EXECUTOR or git config dacc.executor), done (content and landing in one commit), drop, show the state of works",
            work::run_work,
        ),
        &["start", "new", "next", "land", "done", "drop", "state"],
    ),
    outcome_of(
        &command(
            "init",
            "[--doc <directory>] [--dry-run] [--format json]",
            true,
            Cost::Registry,
            "start DACC in a git tree: a registry crate on the facade as a workspace member, dacc.toml, AGENTS.md, the first records and the command that lands the first work; --dry-run names the same paths and writes nothing",
            init::run,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "slice",
            "close <s-slug> [--format json]",
            true,
            Cost::Commit,
            "close a slice on its outcome",
            work::run_slice,
        ),
        &["close"],
    ),
    outcome_of(
        &command(
            "review",
            "snapshot <w-slug> [--format json]",
            true,
            Cost::Registry,
            "pin the working tree (tracked changes and untracked files, not the ignored) as a commit on HEAD under refs/dacc/reviewed/<w-slug> without touching the index, and print its sha for the reviewer; landing or dropping the work removes the ref",
            review_snapshot::run,
        ),
        &["snapshot"],
    ),
    outcome_of(
        &command(
            "journal",
            "hash [<revision>] | merge <base> <ours> <theirs> | import --work <w-slug> [--land <w-slug>[=<commit>]]… [--close-finished-slices] | void <journal.toml#N>… --reason <text> [--work <w-slug>] [--format json]",
            true,
            Cost::Commit,
            "journal services: tree hash, merge driver, import of history, void of a broken event",
            journal::run,
        ),
        &["hash", "merge", "import", "void"],
    ),
    outcome_of(
        &command(
            "metrics",
            "[--since <revision|YYYY-MM-DD>] [--format json]",
            false,
            Cost::Registry,
            "pilot counters (commits with a basis, journal events, radii, stages, drift index) and flow metrics (commits per work, service-commit share, cycle time, claims in flight, known-debt trend, intake age); --since restricts commits per work, the service share, cycle time and landings by executor to the commits after a revision or on and after a committer day",
            metrics::run,
        ),
        &[],
    ),
    outcome_of(
        &command(
            "upgrade",
            "[[<from>] <to>] [--registry] [--full] [--format json]",
            false,
            Cost::Registry,
            "the upgrade steps of DACC between versions, shipped with the tool, so no registry is needed and it works in any directory: the records that need an action first, with their how text, then the rest one line each; without words from the dacc-work pin of the tree to the tool; --registry reads the project's own doc/upgrade records instead; the answer stays within 8 KB, the cut is named, --full lifts it",
            access::run_upgrade,
        ),
        &[],
    ),
];

/// Строка таблицы по имени команды.
pub(crate) fn find(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|command| command.name == name)
}

/// Человеческая справка: та же таблица, что у `help --format json`.
pub(crate) fn usage_text() -> String {
    let mut out =
        String::from("cargo dacc — commit rules and the DACC journal (decisions 8, 14 and 15)\n\n");
    for command in COMMANDS {
        out.push_str(&format!("  cargo dacc {}\n", command.usage_line()));
    }
    out.push_str(
        "\n  The work, slice and journal import commands accept --trailer <trailer> for\n  extra trailer lines of the commit message. Every command accepts --format json;\n  the commands marked `outcome` in `cargo dacc help --format json` end with one\n  dacc-outcome object, the rest answer with their own data object.",
    );
    out
}

/// Название команды в исходе: имя и подкоманда, если она названа первым словом.
pub(crate) fn outcome_name(command: &Command, args: &[OsString]) -> String {
    let sub = args
        .first()
        .and_then(|arg| arg.to_str())
        .filter(|arg| command.subcommands.contains(arg));
    match sub {
        Some(sub) => format!("{} {sub}", command.name),
        None => command.name.to_owned(),
    }
}

/// Исполняет команду; команда-исход в машинном формате печатает исход.
pub(crate) fn run(command: &Command, args: &[OsString]) -> u8 {
    let code = (command.run)(args);
    if command.answer == Answer::Outcome && format::scan(args) == format::Format::Json {
        println!("{}", outcome::render(&outcome_name(command, args), code));
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Имя команды в таблице одно, а использование начинается с флага,
    /// подкоманды, позиционного аргумента или пусто — не с имени команды.
    #[test]
    fn names_are_unique_and_purposes_are_stated() {
        for (at, command) in COMMANDS.iter().enumerate() {
            assert!(
                COMMANDS[..at]
                    .iter()
                    .all(|known| known.name != command.name),
                "{} is listed twice",
                command.name
            );
            assert!(command.purpose.len() > 10, "{}", command.name);
            assert!(!command.usage.starts_with(command.name), "{}", command.name);
            assert!(
                command.answer == Answer::Outcome || command.subcommands.is_empty(),
                "{}",
                command.name
            );
        }
    }

    /// Подкоманда входит в имя исхода, чужое слово — нет.
    #[test]
    fn outcome_name_adds_a_known_subcommand() {
        let words = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        let work = find("work").expect("work in the table");
        assert_eq!(outcome_name(work, &words(&["land", "w-1"])), "work land");
        assert_eq!(outcome_name(work, &words(&["--format", "json"])), "work");
        let commit = find("commit").expect("commit in the table");
        assert_eq!(outcome_name(commit, &words(&["-F", "m"])), "commit");
    }

    /// Справка читает таблицу целиком.
    #[test]
    fn usage_lists_every_command() {
        let text = usage_text();
        for command in COMMANDS {
            assert!(
                text.contains(&format!("  cargo dacc {}\n", command.usage_line())),
                "{}",
                command.name
            );
        }
    }
}
