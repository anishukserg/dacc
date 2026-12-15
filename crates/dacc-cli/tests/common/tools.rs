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
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 9 мест на 2026-12-15")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Подставной `cargo-deny`: на `--version` отвечает, как установленный; на
/// `cargo deny … check` записывает свой argv (по строке на аргумент) в файл
/// `cargo-deny.argv` рядом с собой и выходит с нулём.
pub const FAKE_DENY: &str = "#!/bin/sh
if [ \"$1\" = --version ]; then
    echo 'cargo-deny 0.0.0'
    exit 0
fi
printf '%s\\n' \"$@\" > \"$(dirname \"$0\")/cargo-deny.argv\"
exit 0
";

/// Имя файла с argv последнего вызова подставного `cargo-deny`.
pub const DENY_ARGV: &str = "cargo-deny.argv";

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

/// Путь программы из PATH теста, если она там есть.
pub fn find_in_path(program: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join(program))
        .find(|path| path.is_file())
}

/// Путь программы из PATH теста; нет в PATH — паника с её именем.
pub fn which(program: &str) -> PathBuf {
    find_in_path(program).unwrap_or_else(|| panic!("{program} не найден в PATH"))
}

/// Сценарий, которому нужен настоящий инструмент, без него отказывает одной
/// строкой с его именем, а не общим `assert_eq!` на коде калитки.
pub fn require_tool(tool: &str) {
    assert!(find_in_path(tool).is_some(), "{}", missing_line(tool));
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
