//! Внешние инструменты калитки в тестах (работа w-test-tools-prereq): подставной
//! `cargo-deny` для сценариев, которые гоняют полный ярус во временном
//! репозитории, и отказ одной строкой с именем инструмента, когда настоящий
//! `cargo-nextest` нужен, а его нет.
//!
//! Шаг deny — последний в полном ярусе: сценарий `work land` или `gate --full`
//! доходит до него, только если всё остальное прошло. Сами правила политики
//! зависимостей проверяет не тест инструмента, а `cargo deny` в калитке
//! проекта; тесту нужно лишь, чтобы шаг прошёл. Поэтому каталог подставных
//! инструментов стоит первым в PATH каждого ребёнка `TempRepo`. Тест со своим PATH
//! (`tool_env(("PATH", ..))`) кладёт подмену сам.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Подставной `cargo-deny`: на `--version` отвечает, как установленный, на
/// `cargo deny … check` выходит с нулём.
pub const FAKE_DENY: &str =
    "#!/bin/sh\nif [ \"$1\" = --version ]; then\n    echo 'cargo-deny 0.0.0'\nfi\nexit 0\n";

/// Каталог подставных инструментов в каталоге сценария.
pub const FAKE_TOOLS_DIR: &str = "fake-tools";

/// Кладёт подставной `cargo-deny` в `dir`.
pub fn install_fake_deny(dir: &Path) {
    fs::create_dir_all(dir).expect("каталог подставных инструментов");
    let path = dir.join("cargo-deny");
    fs::write(&path, FAKE_DENY).expect("подставной cargo-deny");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("права подмены");
}

/// Строка отказа без инструмента: имя и команда установки.
pub fn missing_line(tool: &str) -> String {
    format!("{tool} is not installed — cargo install --locked {tool}")
}

fn installed(tool: &str) -> bool {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .any(|dir| dir.join(tool).is_file())
}

/// Сценарий, которому нужен настоящий инструмент, без него отказывает одной
/// строкой с его именем, а не общим `assert_eq!` на коде калитки.
pub fn require_tool(tool: &str) {
    assert!(installed(tool), "{}", missing_line(tool));
}

/// Калитка ребёнка отказала «инструмент не установлен»: сценарий, у которого нет
/// своего PATH, назвал бы отказ только общим `assert_eq!` на коде. Отказ — одна
/// строка с именем инструмента.
pub fn refuse_if_missing(tool: &str, output: &str) {
    assert!(
        !output.contains(&format!("GATE FAIL: {tool} is not installed")),
        "{}",
        missing_line(tool)
    );
}
