//! Модульные тесты разбора манифеста; сборка настоящего крейта — в `tests/`.

use crate::locate::{has_workspace_table, root_dir_allowed};
use std::path::Path;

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

/// Вызов допустим в корне крейта и в его `src/`, но не во вложенном модуле: иначе
/// обход молча сузился бы до каталога модуля.
#[test]
fn the_call_file_must_be_a_crate_root() {
    assert!(root_dir_allowed(Path::new("lib.rs")));
    assert!(root_dir_allowed(Path::new("src/lib.rs")));
    assert!(root_dir_allowed(Path::new("src/main.rs")));
    assert!(!root_dir_allowed(Path::new("src/a/mod.rs")));
    assert!(!root_dir_allowed(Path::new("adr/x.rs")));
    assert!(!root_dir_allowed(Path::new("")));
}
