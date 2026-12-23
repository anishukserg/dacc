//! Различия платформ для хуков: права исполнения и символические ссылки.
//! Unix делает их штатно; на прочих платформах (Windows) права не задаются,
//! а ссылка — явная ошибка. Сборка под Windows не проверялась.

use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Миллисекунды Unix сейчас; часы до эпохи дают нуль.
pub fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

/// Делает файл исполняемым (`0o755`). Вне Unix признака исполнения нет.
pub fn make_executable(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

/// Создаёт в `target` символическую ссылку на `link`. Вне Unix — ошибка
/// `Unsupported`: молчаливая подмена ссылки копией исказила бы дерево.
pub fn symlink(link: &Path, target: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(link, target)
    }
    #[cfg(not(unix))]
    {
        let _ = (link, target);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "symbolic links in the tree are not supported on this platform",
        ))
    }
}

/// Устройство, которое git читает как пустой файл (`core.attributesFile`).
#[cfg(not(windows))]
pub const NULL_DEVICE: &str = "/dev/null";
/// Устройство, которое git читает как пустой файл (`core.attributesFile`).
#[cfg(windows)]
pub const NULL_DEVICE: &str = "NUL";

/// Нулевой id объекта: удаление ссылки или её отсутствие на удалённой
/// стороне. В SHA-1 это 40 нулей, в SHA-256 — 64; длина не зашивается.
pub fn is_null_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte == b'0')
}
