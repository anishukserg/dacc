//! Группа `rules_cases`: правила, проекции и их порождение, поставка и обновление, замороженные образцы.

#[path = "../common/mod.rs"]
mod common;
#[path = "../done_support/mod.rs"]
mod done_support;
#[path = "../regen_support/mod.rs"]
mod regen_support;
#[path = "../work_support/mod.rs"]
mod work_support;

mod frozen_tools_support;
mod rule_pattern_support;

mod clippy_toml_copies;
mod config;
mod config_refusal_code;
mod debt_capacity;
mod derived_autoemit;
mod doc_trailers;
mod emit_all_regen;
mod emit_rules;
mod emit_rules_inventory;
mod frozen_facade_tools;
mod frozen_registry_tools;
mod rule_pattern_alternation;
mod rule_pattern_empty;
mod rule_pattern_gap;
mod rule_pattern_literal;
mod rule_scope_empty;
mod rules_command;
mod rules_ratchet;
mod upgrade_action;
mod upgrade_action_json;
mod upgrade_notes_changelog;
mod upgrade_range;
mod upgrade_shipped;
mod workspace_lints;
mod workspace_snapshot;
