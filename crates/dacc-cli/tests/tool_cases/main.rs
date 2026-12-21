//! Группа `tool_cases`: `init`, совместимость версий инструмента и дерева, пробная версия.

#[path = "../common/mod.rs"]
mod common;
#[path = "../init_support/mod.rs"]
mod init_support;
#[path = "../regen_support/mod.rs"]
mod regen_support;
#[path = "../work_support/mod.rs"]
mod work_support;

mod compat_support;
mod init_command;
mod init_forms;
mod init_refusals;
mod tool_tree_compat;
mod tool_tree_compat_refusals;
mod tool_version;
mod trial_hints;
mod trial_version;
