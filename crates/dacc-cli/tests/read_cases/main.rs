//! Группа `read_cases`: команды чтения — `access`, `digest`, `run`, `status`, метрики и контракт вывода.

#[path = "../common/mod.rs"]
mod common;
#[path = "../work_support/mod.rs"]
mod work_support;

mod access_budget;
mod access_commands;
mod access_contract;
mod access_new_records;
mod access_new_refs;
mod digest_budget;
mod digest_command;
mod digest_logs;
mod digest_nextest;
mod digest_nextest_list;
mod digest_nextest_output;
mod digest_nextest_runs;
mod digest_places;
mod digest_runs;
mod digest_short;
mod drift_index;
mod flow_metrics;
mod inquiry_no_code;
mod json_outcome;
mod metrics_window;
mod output_contract;
mod refs_governed;
mod run_budget;
mod run_command;
mod run_fake;
mod run_invariant;
mod run_json;
mod run_live;
mod run_logs;
mod run_nextest;
mod run_refusals;
mod status_command;
mod status_rules_note;
mod tree_alias;
mod where_component;
