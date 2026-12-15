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
//! cargo dacc review snapshot <w-slug>
//! cargo dacc version | --version [--format json]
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
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 395 мест на 2026-12-15"
)]
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 7 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::assert_is_empty, reason = "LINT-DEBT: 34 места на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(
        clippy::assertions_on_result_states,
        reason = "LINT-DEBT: 27 мест на 2026-12-15"
    )
)]
#![expect(clippy::assigning_clones, reason = "LINT-DEBT: 10 мест на 2026-12-15")]
#![expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "LINT-DEBT: 9 мест на 2026-12-15"
)]
#![expect(clippy::clone_on_ref_ptr, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::cognitive_complexity,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::default_trait_access,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 27 мест на 2026-12-15")]
#![expect(
    clippy::elidable_lifetime_names,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::excessive_nesting,
    reason = "LINT-DEBT: 74 места на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::format_collect, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 111 мест на 2026-12-15"
)]
#![expect(
    clippy::indexing_slicing,
    reason = "LINT-DEBT: 164 места на 2026-12-15"
)]
#![expect(clippy::integer_division, reason = "LINT-DEBT: 12 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 86 мест на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 87 мест на 2026-12-15"
)]
#![expect(clippy::manual_let_else, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::map_err_ignore, reason = "LINT-DEBT: 25 мест на 2026-12-15")]
#![expect(clippy::map_unwrap_or, reason = "LINT-DEBT: 12 мест на 2026-12-15")]
#![expect(clippy::match_same_arms, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![cfg_attr(
    test,
    expect(
        clippy::match_wildcard_for_single_variants,
        reason = "LINT-DEBT: 2 места на 2026-12-15"
    )
)]
#![expect(clippy::mod_module_files, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::needless_continue, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::needless_pass_by_value,
    reason = "LINT-DEBT: 7 мест на 2026-12-15"
)]
#![expect(clippy::option_option, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::partial_pub_fields,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::print_stderr, reason = "LINT-DEBT: 55 мест на 2026-12-15")]
#![expect(clippy::print_stdout, reason = "LINT-DEBT: 146 мест на 2026-12-15")]
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "LINT-DEBT: 6 мест на 2026-12-15"
)]
#![expect(clippy::ref_option, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::semicolon_if_nothing_returned,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 59 мест на 2026-12-15")]
#![expect(clippy::similar_names, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::single_match_else, reason = "LINT-DEBT: 6 мест на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 81 место на 2026-12-15")]
#![expect(
    clippy::struct_excessive_bools,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::struct_field_names,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::too_many_arguments,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::too_many_lines, reason = "LINT-DEBT: 12 мест на 2026-12-15")]
#![expect(clippy::unnecessary_wraps, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(clippy::unused_self, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "LINT-DEBT: 16 мест на 2026-12-15"
)]
#![cfg_attr(
    not(test),
    expect(clippy::wildcard_imports, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![expect(elided_lifetimes_in_paths, reason = "LINT-DEBT: 30 мест на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 85 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(redundant_imports, reason = "LINT-DEBT: 4 места на 2026-12-15")
)]
#![expect(single_use_lifetimes, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 310 мест на 2026-12-15")]
#![expect(unused_qualifications, reason = "LINT-DEBT: 8 мест на 2026-12-15")]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

mod access;
mod attributes;
mod cause;
mod changelog_emit;
mod claims;
mod code;
mod commands;
mod commit;
mod config;
mod executor;
mod format;
mod gate;
mod git;
mod hint;
mod hook_verdict;
mod hooks;
mod import;
mod independence;
mod init;
mod inquiry;
mod journal;
mod journal_merge;
mod journal_tx;
mod journal_void;
mod json_read;
mod land_independence;
mod land_rights;
mod landings;
mod layout;
mod level;
mod lock;
mod loosening;
mod message;
mod message_rules;
mod metrics;
mod next_step;
mod outcome;
mod platform;
mod proof;
mod push_check;
mod record;
mod red_detect;
mod red_range;
mod regen;
mod render;
mod review_binding;
mod review_durable;
mod review_snapshot;
mod rights;
mod rules_emit;
mod test_target;
mod upgrade_steps;
mod version;
mod work;
mod work_args;
mod work_close;
mod work_context;
mod work_done;
mod work_journal;
mod work_land;
mod work_new;
mod work_new_checks;
mod work_new_form;
mod work_next;
mod work_range;
mod work_upgrade;
mod workspace;

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    install_failure_report();
    let mut args: Vec<OsString> = std::env::args_os().skip(1).collect();
    // `cargo dacc …` запускает `cargo-dacc dacc …`.
    if args.first().and_then(|a| a.to_str()) == Some("dacc") {
        args.remove(0);
    }
    let Some(command) = args.first().map(|a| a.to_string_lossy().into_owned()) else {
        eprintln!("{}", commands::usage_text());
        return ExitCode::from(2);
    };
    // `--version` — синоним команды `version`, и только первым словом: ни у одной другой команды
    // такого флага нет (работа w-trial-refusals).
    let command = if command == "--version" {
        "version".to_owned()
    } else {
        command
    };
    let rest = &args[1..];
    // Разбор и справка читают одну таблицу команд (работа w-json-everywhere).
    let code = match command.as_str() {
        "--help" | "-h" => {
            println!("{}", commands::usage_text());
            0
        }
        name => match commands::find(name) {
            Some(known) => commands::run(known, rest),
            None => unknown_command(name, rest),
        },
    };
    ExitCode::from(code)
}

/// Неизвестная команда: отказ с кодом; с `--format json` — исход, как у любой
/// команды.
fn unknown_command(name: &str, rest: &[OsString]) -> u8 {
    let reason = format!("unknown command {name}");
    eprintln!("{reason}\n\n{}", commands::usage_text());
    if format::scan(rest) == format::Format::Json {
        outcome::refused(code::UNKNOWN_COMMAND, &reason);
        println!("{}", outcome::render(name, 2));
    }
    2
}

/// Сбой отвечает машинно, а не падает молча (работа w-legitimate-failure):
/// в режиме `--format json` паника внутреннего нарушения печатает dacc-error
/// с полем legitimate: false — контракт отличает сбой от законного отказа. У
/// команды-исхода последней строкой идёт и исход со сбоем FAIL. В обычном
/// режиме остаётся стандартный вывод паники.
fn install_failure_report() {
    let args: Vec<OsString> = std::env::args_os().collect();
    // Флаги команды кончаются на первом `--`: дальше пути и аргументы cargo.
    let head = args
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or(args.len());
    let json = args[..head]
        .windows(2)
        .any(|pair| pair[0] == "--format" && pair[1] == "json");
    if !json {
        return;
    }
    let mut words = args.iter().skip(1).peekable();
    if words.peek().and_then(|arg| arg.to_str()) == Some("dacc") {
        words.next();
    }
    let command = words
        .next()
        .and_then(|arg| arg.to_str())
        .and_then(commands::find);
    let tail: Vec<OsString> = words.cloned().collect();
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let reason = info.to_string();
        println!("{}", access::error_json(&reason));
        if let Some(known) = command.filter(|known| known.answer == commands::Answer::Outcome) {
            let name = commands::outcome_name(known, &tail);
            println!("{}", outcome::render_panic(&name, &reason));
        }
        default(info);
    }));
}
