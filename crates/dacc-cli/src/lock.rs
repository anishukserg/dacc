//! Межпроцессная блокировка: файл, созданный атомарно, с номером процесса
//! внутри. Модуль самодостаточен (только std), чтобы сценарии могли подключить
//! его файл напрямую и вести захват по шагам.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Блокировка коммита или журнала. Снимается при завершении команды;
/// блокировку умершего процесса снимает ожидающий.
pub(crate) struct Lock {
    path: PathBuf,
}

impl Lock {
    /// Ожидание в секундах из переменной окружения, иначе `default`.
    pub(crate) fn wait_from_env(var: &str, default: Duration) -> Duration {
        std::env::var(var)
            .ok()
            .and_then(|text| text.parse().ok())
            .map_or(default, Duration::from_secs)
    }

    pub(crate) fn acquire(path: &Path, timeout: Duration) -> Result<Lock, String> {
        Lock::acquire_with(path, timeout, &|| {})
    }

    /// Захват с точкой наблюдения `after_judged`: она вызывается сразу после
    /// того, как ожидающий признал держателя умершим, и до снятия блокировки.
    /// Сценарии вклиниваются сюда вторым процессом и воспроизводят гонку.
    pub(crate) fn acquire_with(
        path: &Path,
        timeout: Duration,
        after_judged: &dyn Fn(),
    ) -> Result<Lock, String> {
        let started = Instant::now();
        loop {
            match OpenOptions::new().write(true).create_new(true).open(path) {
                Ok(mut file) => {
                    let _ = writeln!(file, "{}", std::process::id());
                    return Ok(Lock {
                        path: path.to_path_buf(),
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    if holder_is_dead(path) {
                        after_judged();
                        if take_over(path) {
                            continue;
                        }
                    }
                }
                Err(error) => {
                    return Err(format!(
                        "lock {} cannot be created: {error}",
                        path.display()
                    ))
                }
            }
            if started.elapsed() >= timeout {
                return Err(format!(
                    "commit lock not acquired in {}s: {} ({})",
                    timeout.as_secs(),
                    describe_holder(path),
                    path.display()
                ));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Сколько файл блокировки без номера процесса считается захватываемым прямо
/// сейчас: живой процесс пишет номер сразу после атомарного создания файла.
const PIDLESS_LOCK_GRACE: Duration = Duration::from_secs(10);

/// Номер процесса из файла блокировки.
fn holder_pid(path: &Path) -> Option<u32> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse().ok())
}

/// Блокировка брошена. С номером процесса — процесс завершился. Без номера —
/// файл старше `PIDLESS_LOCK_GRACE`: так выглядит след flock прежнего скрипта
/// коммита или процесса, умершего между созданием файла и записью номера.
fn holder_is_dead(path: &Path) -> bool {
    match holder_pid(path) {
        Some(pid) => !pid_is_alive(pid),
        None => fs::metadata(path)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > PIDLESS_LOCK_GRACE),
    }
}

/// Процесс жив. Быстрый путь — `/proc`; без него (macOS, BSD) вопрос уходит
/// команде `kill -0`.
fn pid_is_alive(pid: u32) -> bool {
    if Path::new("/proc/self").exists() {
        return Path::new("/proc").join(pid.to_string()).exists();
    }
    alive_by_kill(pid)
}

/// `kill -0 <pid>`: успех — жив; ESRCH («No such process») — мёртв; любой
/// другой отказ (EPERM — чужой процесс) и невозможность спросить считаются
/// «жив»: живого держателя нельзя снимать по догадке.
pub(crate) fn alive_by_kill(pid: u32) -> bool {
    let answer = Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output();
    match answer {
        Ok(output) => {
            output.status.success()
                || !String::from_utf8_lossy(&output.stderr).contains("No such process")
        }
        Err(_) => true,
    }
}

/// Снятие брошенной блокировки. Файл переименовывается в уникальное надгробие
/// `<lock>.stale.<pid>.<nanos>`: rename атомарен, из нескольких ожидающих он
/// удаётся одному. Затем приговор перечитывается по самому надгробию: если
/// между приговором и rename блокировку успел взять другой ожидающий, надгробие
/// хранит его живой номер, и файл возвращается на место. Истина — блокировка
/// свободна (снята нами или уже снята другим): можно сразу пробовать создание.
/// Остаточное окно — между rename и возвратом чужой живой блокировки — требует
/// третьего ожидающего ровно в этот момент, а не любого, дошедшего до снятия.
fn take_over(path: &Path) -> bool {
    let tombstone = tombstone_of(path);
    match fs::rename(path, &tombstone) {
        Ok(()) if holder_is_dead(&tombstone) => {
            let _ = fs::remove_file(&tombstone);
            true
        }
        Ok(()) => {
            restore(path, &tombstone);
            false
        }
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

/// Возвращает чужую живую блокировку из надгробия. `hard_link` не затирает
/// файл, появившийся на месте блокировки за это время.
fn restore(path: &Path, tombstone: &Path) {
    match fs::hard_link(tombstone, path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => {
            let _ = fs::rename(tombstone, path);
        }
    }
    let _ = fs::remove_file(tombstone);
}

/// Уникальное имя надгробия рядом с блокировкой.
fn tombstone_of(path: &Path) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".stale.{}.{nanos}", std::process::id()));
    PathBuf::from(name)
}

/// Кто держит блокировку — для отказа по тайм-ауту.
fn describe_holder(path: &Path) -> String {
    match holder_pid(path) {
        Some(pid) => format!("held by process {pid}"),
        None => format!(
            "lock file without a process id is younger than {}s",
            PIDLESS_LOCK_GRACE.as_secs()
        ),
    }
}
