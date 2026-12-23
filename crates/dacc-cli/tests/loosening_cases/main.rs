//! Группа `loosening_cases`: храповик ослаблений — правила, образцы, слияния, долг и допуски.

#[path = "../common/mod.rs"]
mod common;
#[path = "../regen_support/mod.rs"]
mod regen_support;

mod loosening_base;
mod merge;

mod changelog_loosening;
mod commit_test_profile_loosening;
mod debt_capacity_loosening;
mod derived_loosening;
mod derived_paths_loosening;
mod harness_false_targets_loosening;
mod knob_since_loosening;
mod level_loosening;
mod lint_debt_loosening;
mod loosen_right;
mod loosening;
mod loosening_acyclic;
mod loosening_banned_edges;
mod loosening_build_scripts;
mod loosening_dup_defs_step;
mod loosening_graph;
mod loosening_members_glob;
mod loosening_pattern_alternation;
mod loosening_pattern_gap;
mod loosening_pattern_inventory;
mod loosening_pattern_literal;
mod loosening_patterns;
mod loosening_required_attr;
mod loosening_rule_scope;
mod loosening_rule_tests;
mod merge_attributes;
mod merge_loosening;
mod merge_loosening_knobs;
mod merge_loosening_records;
mod quality_files_loosening;
mod scope_knob_direction;
mod tests_floor_loosening;
