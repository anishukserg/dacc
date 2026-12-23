//! Замок «каталог сборки в работе» (ADR-2026-086, правка круга 1 работы w-build-dir-sweep).
//! Замки cargo держатся только на время сборки, а тестовые бинари запускаются после неё и до записи
//! журнала использования, поэтому соседняя чистка, судя по старому журналу, удалила бы то, что прогон
//! dacc использует прямо сейчас. Свой замок — `<каталог сборки>/dacc-sweep/use.lock`, flock на открытом
//! файле: команда dacc, что собирает в каталоге, держит его общим с запуска cargo до записи журнала
//! ([`hold`]); чистка берёт его исключительно, без ожидания ([`exclusive`]), и занятый каталог
//! пропускает с причиной [`IN_PROGRESS`]. Замок отпускает операционная система, когда процесс умер.

use super::used::JOURNAL_DIR;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::Path;

/// Файл замка в каталоге журнала.
pub(super) const USE_LOCK: &str = "use.lock";

/// Причина пропуска каталога, в котором сейчас собирает другой прогон dacc.
pub(super) const IN_PROGRESS: &str = "dacc build in progress";

/// Общий замок каталога сборки: держится, пока значение живо.
#[must_use = "the lock is held only while the value lives"]
pub(crate) struct Building {
    _file: File,
}

/// Открытый, созданный при нужде файл замка каталога `dir`.
fn open(dir: &Path) -> std::io::Result<File> {
    let place = dir.join(JOURNAL_DIR);
    fs::create_dir_all(&place)?;
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(place.join(USE_LOCK))
}

/// Общий замок каталога сборки `dir`, пока команда собирает в нём. Каталога нет или замок не
/// взять — `None`: сборка идёт без замка, а чистка того же каталога не возьмёт и своего. Занят
/// чисткой — строка ожидания на stderr и ожидание, как у cargo («Blocking waiting for file lock»).
pub(crate) fn hold(dir: &Path) -> Option<Building> {
    hold_noting(dir, &mut std::io::stderr())
}

/// [`hold`] со строкой ожидания в `out`.
pub(super) fn hold_noting(dir: &Path, out: &mut impl Write) -> Option<Building> {
    if !dir.is_dir() {
        return None;
    }
    let file = open(dir).ok()?;
    match file.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            let line = format!("dacc: waiting for a sweep of {} to finish\n", dir.display());
            // Строка — только сообщение: не вышла, ожидание всё равно идёт.
            let _ = out.write_all(line.as_bytes());
            file.lock_shared().ok()?;
        }
        Err(TryLockError::Error(_)) => return None,
    }
    Some(Building { _file: file })
}

/// Исключительный замок каталога `dir` без ожидания; держится, пока файл не закрыт. Занят — причина
/// [`IN_PROGRESS`], не взят по иной причине — она словами.
pub(super) fn exclusive(dir: &Path) -> Result<File, String> {
    let file = open(dir).map_err(|error| format!("dacc lock {USE_LOCK} not opened: {error}"))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(IN_PROGRESS.to_owned()),
        Err(TryLockError::Error(error)) => Err(format!("dacc lock {USE_LOCK} not taken: {error}")),
    }
}
