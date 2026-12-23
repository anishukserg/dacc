//! Чистка одного профиля (ADR-2026-086, п. «Третье», «Пятое»). Перед чисткой — неблокирующая
//! исключительная блокировка каждого из трёх файлов замков cargo: занят хоть один — профиль
//! пропущен с причиной, а блокировка держится до конца удаления. В `.fingerprint`, `deps`, `build`
//! и `examples` удаляются записи `<имя>-<16 hex>[.<расширение>]`, чей хэш журнал знает давно
//! (`now - max(использовано, самое новое время внутри записи) > окно`) или не знает вовсе, а сама
//! запись, по самому новому времени внутри неё, старше окна; в `incremental` —
//! каталоги `<крейт>-<13 base36>`, чья самая новая запись старше окна. Ссылки не удаляются и не
//! проходятся; имя не той формы не трогается; файлы корня профиля и прочие каталоги — тоже.

use super::form::{is_incremental, unit_hash};
use super::guard::{is_real_dir, FINGERPRINT};
use std::collections::BTreeMap;
use std::fs::{self, File, Metadata, TryLockError};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Три файла замков cargo в корне профиля (cargo 1.99).
const LOCKS: [&str; 3] = [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"];

/// Подкаталоги профиля, чьи записи называют хэш единицы.
const UNIT_DIRS: [&str; 4] = [FINGERPRINT, "deps", "build", "examples"];

/// Подкаталог инкрементальных сборок rustc: хэш другой, по журналу не сопоставляется.
const INCREMENTAL: &str = "incremental";

/// Что чистка сделала в одном профиле (или сделала бы при сухом прогоне).
#[derive(Debug, Default)]
pub(crate) struct Profile {
    pub(crate) name: String,
    /// Удалённых записей.
    pub(crate) removed: usize,
    /// Их размер в байтах (обычные файлы внутри, ссылки не считаются).
    pub(crate) bytes: u64,
    /// Записей нужной формы, оставленных: использованы за окно или моложе окна.
    pub(crate) kept: usize,
    /// Причина, по которой профиль пропущен целиком.
    pub(crate) skipped: Option<String>,
    /// Записи, которые не удалось удалить, с причиной.
    pub(crate) failed: Vec<String>,
}

/// Приговор: журнал, окно, «сейчас» и сухой прогон.
pub(super) struct Judge<'a> {
    pub(super) journal: &'a BTreeMap<String, u64>,
    /// Окно хранения в секундах.
    pub(super) window: u64,
    pub(super) now: u64,
    pub(super) dry_run: bool,
}

impl Judge<'_> {
    /// Единица с хэшем `hash` и самым новым временем `newest` внутри записи не нужна: ни журнал, ни
    /// запись не называют использования за окно. Свежий файл спасает запись, о которой журнал помнит
    /// давно: cargo не трогает время свежей единицы, и новое время значит «только что собрано» — сборкой,
    /// которой dacc не видит (алиас `cargo dacc`, IDE, cargo вручную). Журнал не знает хэша — судит
    /// одно время записи.
    fn unit_stale(&self, hash: &str, newest: u64) -> bool {
        let last = self
            .journal
            .get(hash)
            .map_or(newest, |seen| (*seen).max(newest));
        self.now.saturating_sub(last) > self.window
    }

    /// Инкрементальный каталог с самой новой записью `newest` не нужен: она старше окна.
    fn incremental_stale(&self, newest: u64) -> bool {
        self.now.saturating_sub(newest) > self.window
    }
}

/// Чистит профиль `path`.
pub(super) fn clean_profile(path: &Path, judge: &Judge<'_>) -> Profile {
    let mut profile = Profile {
        name: path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        ..Profile::default()
    };
    let _held = match hold_locks(path) {
        Ok(held) => held,
        Err(why) => {
            profile.skipped = Some(why);
            return profile;
        }
    };
    for sub in UNIT_DIRS {
        for entry in entries(&path.join(sub)) {
            let Some(hash) = entry.name.as_deref().and_then(unit_hash) else {
                continue;
            };
            let size = extent(&entry.path, &entry.meta);
            let stale = judge.unit_stale(hash, size.newest);
            decide(&entry, &size, stale, judge, &mut profile);
        }
    }
    for entry in entries(&path.join(INCREMENTAL)) {
        if !entry.name.as_deref().is_some_and(is_incremental) || !entry.meta.is_dir() {
            continue;
        }
        let size = extent(&entry.path, &entry.meta);
        let stale = judge.incremental_stale(size.newest);
        decide(&entry, &size, stale, judge, &mut profile);
    }
    profile
}

/// Запись каталога: путь, имя (не UTF-8 — `None`) и метаданные без перехода по ссылке.
struct Child {
    path: PathBuf,
    name: Option<String>,
    meta: Metadata,
}

/// Прямые дети каталога `dir`, кроме ссылок. Сам `dir`, будучи ссылкой или не каталогом, не читается.
fn entries(dir: &Path) -> Vec<Child> {
    if !is_real_dir(dir) {
        return Vec::new();
    }
    let Ok(listing) = fs::read_dir(dir) else {
        return Vec::new();
    };
    listing
        .flatten()
        .filter_map(|entry| {
            let meta = fs::symlink_metadata(entry.path()).ok()?;
            (!meta.file_type().is_symlink()).then(|| Child {
                name: entry.file_name().to_str().map(str::to_owned),
                path: entry.path(),
                meta,
            })
        })
        .collect()
}

/// Исполняет приговор над записью: оставляет, считает или удаляет.
fn decide(entry: &Child, size: &Extent, stale: bool, judge: &Judge<'_>, profile: &mut Profile) {
    if !stale {
        profile.kept += 1;
        return;
    }
    if !judge.dry_run {
        #[cfg(test)]
        before_removal(&entry.path);
        let gone = if entry.meta.is_dir() {
            fs::remove_dir_all(&entry.path)
        } else {
            fs::remove_file(&entry.path)
        };
        if let Err(error) = gone {
            profile
                .failed
                .push(format!("{}: {error}", entry.path.display()));
            return;
        }
    }
    profile.removed += 1;
    profile.bytes += size.bytes;
}

/// Наблюдатель тестов: что держится в миг между приговором и удалением (замки).
#[cfg(test)]
pub(super) type Hook = Box<dyn Fn(&Path)>;

// Точка наблюдения тестов между приговором и удалением.
#[cfg(test)]
thread_local! {
    pub(super) static BEFORE_REMOVAL: std::cell::RefCell<Option<Hook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn before_removal(path: &Path) {
    BEFORE_REMOVAL.with(|hook| {
        if let Some(hook) = &*hook.borrow() {
            hook(path);
        }
    });
}

/// Время изменения в секундах Unix; неизвестное — «в далёком будущем»: запись остаётся.
fn modified(meta: &Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(u64::MAX, |since| since.as_secs())
}

/// Размер обычных файлов внутри записи и время самой новой записи в ней, без перехода по ссылкам.
struct Extent {
    bytes: u64,
    newest: u64,
}

fn extent(path: &Path, meta: &Metadata) -> Extent {
    let mut total = Extent {
        bytes: if meta.is_file() { meta.len() } else { 0 },
        newest: modified(meta),
    };
    let mut pending = if meta.is_dir() {
        vec![path.to_owned()]
    } else {
        Vec::new()
    };
    while let Some(dir) = pending.pop() {
        let Ok(listing) = fs::read_dir(&dir) else {
            continue;
        };
        for child in listing.flatten() {
            let Ok(child_meta) = fs::symlink_metadata(child.path()) else {
                continue;
            };
            if child_meta.file_type().is_symlink() {
                continue;
            }
            total.newest = total.newest.max(modified(&child_meta));
            if child_meta.is_dir() {
                pending.push(child.path());
            } else {
                total.bytes += child_meta.len();
            }
        }
    }
    total
}

/// Неблокирующая исключительная блокировка файлов замков профиля, какие есть. Занят хоть один или
/// не открывается — причина пропуска; иначе открытые файлы держат блокировку, пока их не отпустят.
fn hold_locks(profile: &Path) -> Result<Vec<File>, String> {
    let mut held = Vec::new();
    for name in LOCKS {
        let path = profile.join(name);
        if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
            continue;
        }
        let file =
            File::open(&path).map_err(|error| format!("cargo lock {name} not opened: {error}"))?;
        match file.try_lock() {
            Ok(()) => held.push(file),
            Err(TryLockError::WouldBlock) => return Err(format!("cargo lock {name} is held")),
            Err(TryLockError::Error(error)) => {
                return Err(format!("cargo lock {name} not taken: {error}"));
            }
        }
    }
    Ok(held)
}
