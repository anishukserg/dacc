//! Модульные тесты разбора манифеста; сборка настоящего крейта — в `tests/`.

use crate::locate::has_workspace_table;

/// Таблица `[workspace]` узнаётся по заголовку, а не по подстроке.
#[test]
fn the_workspace_table_is_recognised_by_its_header() {
    assert!(has_workspace_table("[workspace]\nmembers = []\n"));
    assert!(has_workspace_table("[package]\n\n[workspace] # корень\n"));
    assert!(has_workspace_table(
        "[workspace.package]\nversion = \"1\"\n"
    ));
    assert!(!has_workspace_table("[package]\nname = \"a\"\n"));
    assert!(!has_workspace_table("# [workspace]\n[package]\n"));
    assert!(!has_workspace_table("[workspace-hack]\n"));
}
