//! Транзакция записи журнала (работа w-journal-atomic-write, ADR-2026-057):
//! атомарная замена файла и отказ на грязном журнале.
//!
//! Прерванный запуск (Ctrl-C или kill во время калитки) пропускает откат и
//! оставляет в рабочем дереве события без коммита. Свёртка читает рабочее
//! дерево, поэтому такое событие стало бы правдой — например, призрачный
//! `started` занял бы место в лимите незавершённой работы. Команды, пишущие
//! журнал, отказывают на грязном журнале; читающие — отвечают, но предупреждают
//! в stderr, чтобы вывод stdout оставался пригодным для разбора машиной.

use crate::code;
use crate::git;
use crate::work::{refused, Context, Refusal};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Журнал рабочего дерева отличается от закоммиченного: изменён, в индексе
/// без коммита или ещё не отслеживается. `None` — git не ответил, и повода
/// отказывать нет.
pub(crate) fn dirty_problem(repo: &git::Repo) -> Option<String> {
    let relative = repo.config.journal_file();
    let status = git::read(
        &repo.root,
        &[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            &relative,
        ],
    )?;
    if status.is_empty() {
        return None;
    }
    Some(format!(
        "journal {relative} has uncommitted changes (leftovers of an interrupted run?); \
         restore it with `git checkout -- {relative}` or commit it, then repeat the command"
    ))
}

/// Отказ мутирующей команды на грязном журнале.
pub(crate) fn ensure_clean(repo: &git::Repo) -> Result<(), Refusal> {
    match dirty_problem(repo) {
        Some(problem) => Err(refused(code::JOURNAL_DIRTY, problem)),
        None => Ok(()),
    }
}

impl Context {
    /// Открытие для команды, пишущей журнал: грязный журнал — отказ до
    /// всякой работы, а не после минут калитки.
    pub fn open_for_write() -> Result<Context, Refusal> {
        let context = Context::open()?;
        ensure_clean(&context.repo)?;
        Ok(context)
    }

    /// Открытие для читающей команды: ответ даётся, предупреждение — в stderr.
    pub fn open_reading() -> Result<Context, Refusal> {
        let context = Context::open()?;
        if let Some(problem) = dirty_problem(&context.repo) {
            eprintln!("warning: {problem} [{}]", code::JOURNAL_DIRTY);
        }
        Ok(context)
    }
}

/// Временный файл рядом с целевым: переименование в пределах одного каталога
/// атомарно.
fn temp_path(file: &Path) -> PathBuf {
    let mut name = file.file_name().unwrap_or_default().to_owned();
    name.push(format!(".tmp.{}", std::process::id()));
    file.with_file_name(name)
}

/// Атомарная запись: временный файл, синхронизация, переименование поверх
/// целевого. Читатель видит прежний файл целиком или новый целиком; при любой
/// ошибке временный файл удаляется.
pub(crate) fn write_atomic(file: &Path, text: &str) -> io::Result<()> {
    let temp = temp_path(file);
    let written = (|| {
        let mut handle = File::create(&temp)?;
        handle.write_all(text.as_bytes())?;
        handle.sync_all()?;
        drop(handle);
        fs::rename(&temp, file)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp);
        return written;
    }
    // Запись о переименовании тоже должна пережить сбой питания; ошибка здесь
    // не отменяет уже выполненную замену.
    if let Some(dir) = file.parent() {
        if let Ok(handle) = File::open(dir) {
            let _ = handle.sync_all();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Замена файла оставляет новый текст и не оставляет временного файла.
    #[test]
    fn write_atomic_replaces_the_file_and_leaves_no_temp() {
        let dir = std::env::temp_dir().join(format!("dacc-atomic-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("journal.toml");
        fs::write(&file, "old").unwrap();
        write_atomic(&file, "new").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");
        assert!(!temp_path(&file).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Ошибка записи удаляет временный файл: целевой каталог — не файл.
    #[test]
    fn write_atomic_cleans_the_temp_on_failure() {
        let dir = std::env::temp_dir().join(format!("dacc-atomic-fail-{}", std::process::id()));
        let target = dir.join("journal.toml");
        fs::create_dir_all(&target).unwrap();
        assert!(write_atomic(&target, "new").is_err());
        assert!(!temp_path(&target).exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
