//! Группа `gate_cases`: калитка — шаги и ярусы, добавочные шаги, сверка с историей и записи ярусов.

#[path = "../common/mod.rs"]
mod common;
#[path = "../done_support/mod.rs"]
mod done_support;
#[path = "../independence_support/mod.rs"]
mod independence_support;
#[path = "../recheck_support/mod.rs"]
mod recheck_support;
#[path = "../work_support/mod.rs"]
mod work_support;

mod gate;
mod gate_attack_log;
mod gate_deny_step;
mod gate_diag;
mod gate_export_lock;
mod gate_extra_steps;
mod gate_extra_steps_closing;
mod gate_extra_steps_loosening;
mod gate_graph_rule;
mod gate_history_evidence;
mod gate_landing_range;
mod gate_landing_recheck;
mod gate_members_glob;
mod gate_nextest;
mod gate_nextest_targets;
mod gate_nextest_tool;
mod gate_pattern_inventory;
mod gate_remote_tests;
mod gate_required_attr;
mod gate_rule_scope;
mod gate_rule_tests_field;
mod gate_rules;
mod gate_sweep;
mod gate_target;
mod gate_test_profile;
mod gate_tests_floor;
mod gate_tree;
mod gate_walk_targets;
mod records_tier_commit;
mod records_tier_gate;
mod records_tier_landing;
mod records_tier_paths;
mod records_tier_proof;
