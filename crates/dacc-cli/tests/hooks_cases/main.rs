//! Группа `hooks_cases`: хуки git (pre-commit, pre-push, push-check, вердикт хука), команды `commit` и
//! `msg-check` (эргономика, гигиена, блокировка и её гонка, правила, git как данные), страж снимка ревью,
//! границы имён, обёртки ночного яруса и политика CI.

#[path = "../common/mod.rs"]
mod common;
#[path = "../done_support/mod.rs"]
mod done_support;
#[path = "../independence_support/mod.rs"]
mod independence_support;
#[path = "../push_support/mod.rs"]
mod push_support;
#[path = "../recheck_support/mod.rs"]
mod recheck_support;
#[path = "../work_support/mod.rs"]
mod work_support;

mod forged_support;

mod ci_policy;
mod commit_ergonomics;
mod commit_hygiene;
mod commit_lock;
mod commit_rules;
mod gate_cycles_script;
mod git_data_config;
mod hook_verdict;
mod hooks_install;
mod inflight_content_guard;
mod lock_race;
mod names_boundary;
mod names_history_boundary;
mod nightly_wrappers;
mod pre_commit;
mod pre_push;
mod pre_push_ranges;
mod push_check;
mod push_check_judges;
mod push_end_to_end;
