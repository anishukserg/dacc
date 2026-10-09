//! Слияние журнала в git (решение 57).
//!
//! Журнал работы — файл, куда параллельные ветки дописывают события в конец.
//! Без стратегии слияния два дописывания в одном месте конфликтуют; встроенная
//! `union` сливает построчно и портит таблицы (общие строки двух добавок
//! сливаются в одну). Поэтому `hooks install` объявляет в `.gitattributes` в
//! корне репозитория драйвер `dacc-journal` и настраивает его в репозитории:
//! `cargo dacc journal merge %O %A %B`. Настройка драйвера локальна и в клон не
//! попадает: без неё (установка не запускалась) git не находит драйвер и
//! откатывается к обычному слиянию — показывает конфликт, а не портит журнал.

use crate::git::{self, Repo};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Имя драйвера слияния.
const DRIVER: &str = "dacc-journal";

/// Команда драйвера: git подставляет базу, нашу и чужую версии.
const DRIVER_COMMAND: &str = "cargo dacc journal merge %O %A %B";

/// Строка атрибута журнала.
fn line(journal: &str) -> String {
    format!("{journal} merge={DRIVER}")
}

/// Дописывает строку журнала в `.gitattributes` корня, если её там нет.
/// Существующие строки не переупорядочиваются и не переписываются; файла нет —
/// он создаётся. `Ok(true)` — файл изменён.
fn ensure_line(root: &Path, journal: &str) -> std::io::Result<bool> {
    let path = root.join(".gitattributes");
    let wanted = line(journal);
    let mut text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    if text.lines().any(|existing| existing.trim() == wanted) {
        return Ok(false);
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&wanted);
    text.push('\n');
    fs::write(&path, text)?;
    Ok(true)
}

/// Шаг установки: атрибут и драйвер слияния журнала. Возвращает код возврата
/// команды. Настройка драйвера записывается тем же значением, повтор безвреден.
pub fn ensure(repo: &Repo) -> u8 {
    for (key, value) in [
        (format!("merge.{DRIVER}.name"), "DACC append-only journal"),
        (format!("merge.{DRIVER}.driver"), DRIVER_COMMAND),
    ] {
        if !git::succeeds(&repo.root, &["config", &key, value]) {
            eprintln!("{key} is not set");
            return 2;
        }
    }
    match ensure_line(&repo.root, &repo.config.journal_file()) {
        Ok(changed) => {
            let what = if changed { "written" } else { "present" };
            println!(
                ".gitattributes: {} {what}",
                line(&repo.config.journal_file())
            );
            0
        }
        Err(error) => {
            eprintln!(".gitattributes not written: {error}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("dacc-attr-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("каталог");
        path
    }

    #[test]
    fn creates_the_file_and_is_idempotent() {
        let root = dir("create");
        assert!(ensure_line(&root, "doc/journal.toml").expect("запись"));
        assert!(!ensure_line(&root, "doc/journal.toml").expect("повтор"));
        let text = fs::read_to_string(root.join(".gitattributes")).expect("файл");
        assert_eq!(text, "doc/journal.toml merge=dacc-journal\n");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn appends_without_touching_existing_lines() {
        let root = dir("append");
        fs::write(
            root.join(".gitattributes"),
            "*.rs text eol=lf\n*.png binary",
        )
        .expect("файл");
        assert!(ensure_line(&root, "doc/journal.toml").expect("запись"));
        let text = fs::read_to_string(root.join(".gitattributes")).expect("файл");
        assert_eq!(
            text,
            "*.rs text eol=lf\n*.png binary\ndoc/journal.toml merge=dacc-journal\n"
        );
        let _ = fs::remove_dir_all(root);
    }
}
