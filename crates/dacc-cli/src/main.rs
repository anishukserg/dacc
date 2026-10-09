//! `cargo dacc` — the commit-message rules, check gate, git hooks and work log
//! of DACC.
//!
//! ```text
//! cargo dacc commit (-F <message-file> | -m <text>…) [--log <file>] [--timeout <seconds>] [-- <paths…>]
//! cargo dacc msg-check [--form-only] <message> | --range <range>
//! cargo dacc gate [--repo <directory>] [--journal-only] [<tree>]
//! cargo dacc hook pre-commit | commit-msg <message> | pre-push <remote> <url>
//! cargo dacc hooks install [--force]
//! cargo dacc work start | next | land | drop | state …
//! cargo dacc slice close <s-slug>
//! cargo dacc journal hash [<revision>] | import --work <w-slug> [--land <w-slug>[=<commit>]]… [--close-finished-slices]
//! ```
//!
//! What a project may customize is read by the `config` module from
//! `dacc.toml`; what is not customizable lives in the `layout` module. Without
//! a config file the behavior is unchanged. There are no external dependencies:
//! the hook builds the tool, and the build does not pull in a crate graph.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

mod access;
mod attributes;
mod cause;
mod claims;
mod code;
mod commit;
mod config;
mod format;
mod gate;
mod git;
mod hint;
mod hook_verdict;
mod hooks;
mod import;
mod inquiry;
mod journal;
mod journal_merge;
mod journal_tx;
mod journal_void;
mod json_read;
mod land_rights;
mod layout;
mod lock;
mod loosening;
mod message;
mod message_rules;
mod metrics;
mod next_step;
mod platform;
mod proof;
mod record;
mod render;
mod rules_emit;
mod version;
mod work;
mod work_args;
mod work_close;
mod work_context;
mod work_journal;
mod work_land;
mod work_new;
mod work_next;
mod work_upgrade;
mod workspace;

use std::ffi::OsString;
use std::process::ExitCode;

const USAGE: &str = "cargo dacc — commit rules and the DACC journal (decisions 8, 14 and 15)

  cargo dacc commit (-F <message-file> | -m <text>…) [--log <file>] [--timeout <seconds>] [-- <paths…>]
  cargo dacc msg-check [--form-only] <message> | --range <range>
  cargo dacc map [--format json|xml]
  cargo dacc where --file <path> [--format json|xml]
  cargo dacc emit all|workspace|rules [--check]
  cargo dacc ls <kind> [--status <status>] [--format json]
  cargo dacc show <id> [--format json]
  cargo dacc refs <id> [--format json]
  cargo dacc find <text> [--format json]
  cargo dacc brief [--format json]
  cargo dacc state [--format json]
  cargo dacc status [--format json]
  cargo dacc board [--format json]
  cargo dacc drift [--format json]
  cargo dacc conformance [--format json]
  cargo dacc survey [--emit <path>]
  cargo dacc help [--format json]
  cargo dacc gate [--repo <directory>] [--journal-only] [<tree>]
  cargo dacc hook pre-commit | commit-msg <message> | pre-push <remote> <url>
  cargo dacc hooks install [--force]
  cargo dacc work start <w-slug> | next [--format json] | land <w-slug> [--commit <revision>] | drop <w-slug> --reason <reason> | state [<w-slug>]
  cargo dacc slice close <s-slug>
  cargo dacc journal hash [<revision>]
  cargo dacc journal import --work <w-slug> [--close-finished-slices]
  cargo dacc metrics
  cargo dacc upgrade [<from>] <to>

  The work, slice and journal import commands accept --trailer <trailer> for
  extra trailer lines of the commit message.";

fn main() -> ExitCode {
    install_failure_report();
    let mut args: Vec<OsString> = std::env::args_os().skip(1).collect();
    // `cargo dacc …` запускает `cargo-dacc dacc …`.
    if args.first().and_then(|a| a.to_str()) == Some("dacc") {
        args.remove(0);
    }
    let Some(command) = args.first().map(|a| a.to_string_lossy().into_owned()) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let rest = &args[1..];
    let code = match command.as_str() {
        "commit" => commit::run(rest),
        "map" => access::run_map(rest),
        "where" => access::run_where(rest),
        "emit" => access::run_emit(rest),
        "ls" => access::run_ls(rest),
        "show" => access::run_show(rest),
        "refs" => access::run_refs(rest),
        "find" => access::run_find(rest),
        "brief" => access::run_brief(rest),
        "state" => access::run_state(rest),
        "status" => access::run_status(rest),
        "board" => access::run_board(rest),
        "drift" => access::run_drift(rest),
        "conformance" => access::run_conformance(rest),
        "survey" => access::run_survey(rest),
        "msg-check" => message::run(rest),
        "gate" => gate::run(rest),
        "hook" => hooks::run(rest),
        "hooks" => hooks::install(rest),
        "work" => work::run_work(rest),
        "slice" => work::run_slice(rest),
        "journal" => journal::run(rest),
        "metrics" => metrics::run(rest),
        "upgrade" => work::run_upgrade(rest),
        "help" => access::run_help(rest),
        "--help" | "-h" => {
            println!("{USAGE}");
            0
        }
        other => {
            eprintln!("unknown command {other}\n\n{USAGE}");
            2
        }
    };
    ExitCode::from(code)
}

/// Сбой отвечает машинно, а не падает молча (работа w-legitimate-failure):
/// в режиме `--format json` паника внутреннего нарушения печатает dacc-error
/// с полем legitimate: false — контракт отличает сбой от законного отказа. В
/// обычном режиме остаётся стандартный вывод паники.
fn install_failure_report() {
    let args: Vec<OsString> = std::env::args_os().collect();
    let json = args
        .windows(2)
        .any(|pair| pair[0] == "--format" && pair[1] == "json");
    if !json {
        return;
    }
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        println!("{}", access::error_json(&info.to_string()));
        default(info);
    }));
}
