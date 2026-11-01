//! Журнал прогона `cargo dacc run` (решение 73, работа w-dacc-run): полный вывод
//! cargo лежит в `<target_directory>/dacc-run/<глагол>-<мс>-<pid>.log`. Время
//! и pid в имени не дают параллельным прогонам перетереть друг друга. Каталог
//! хранит не больше [`KEEP`] журналов этой формы: более старые по времени в имени
//! удаляются, файлы другой формы не трогаются.

use super::run_args::VERBS;
use crate::code;
use crate::work::{usage, Refusal};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Сколько журналов прогонов хранит каталог.
pub(super) const KEEP: usize = 20;

/// Подкаталог каталога сборки.
const DIR: &str = "dacc-run";

/// Путь нового журнала: каталог создан, лишние старые журналы удалены так, что
/// вместе с новым их не больше [`KEEP`], пустой файл журнала создан.
pub(super) fn new_log(target: &Path, verb: &str) -> Result<PathBuf, Refusal> {
    let dir = target.join(DIR);
    fs::create_dir_all(&dir).map_err(|error| {
        usage(
            code::RUN_NOT_STARTED,
            format!("run: log directory {} not created: {error}", dir.display()),
        )
    })?;
    rotate(&dir);
    // Файл создаётся сразу и без перезаписи: имя занято, пока cargo ещё не
    // начал, и раннер может назвать путь до первой строки вывода.
    let path = dir.join(name(verb, now_ms(), std::process::id()));
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| {
            usage(
                code::RUN_NOT_STARTED,
                format!("run: log {} not created: {error}", path.display()),
            )
        })?;
    Ok(path)
}

/// Имя журнала: глагол, миллисекунды Unix и pid процесса.
fn name(verb: &str, ms: u128, pid: u32) -> String {
    format!("{verb}-{ms}-{pid}.log")
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

/// Время и pid из имени журнала формы `<глагол>-<мс>-<pid>.log`; всякое другое
/// имя — не журнал раннера, и каталог его не трогает.
fn stamp(name: &str) -> Option<(u128, u32)> {
    let (verb, rest) = name.strip_suffix(".log")?.split_once('-')?;
    if !VERBS.contains(&verb) {
        return None;
    }
    let (ms, pid) = rest.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if !digits(ms) || !digits(pid) {
        return None;
    }
    Some((ms.parse().ok()?, pid.parse().ok()?))
}

/// Удаляет самые старые журналы формы, оставляя место новому. Обычные файлы
/// только: каталог и ссылка с таким именем не журнал.
fn rotate(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut logs: Vec<((u128, u32), PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| Some((stamp(entry.file_name().to_str()?)?, entry.path())))
        .collect();
    logs.sort();
    let excess = (logs.len() + 1).saturating_sub(KEEP);
    for (_, path) in logs.into_iter().take(excess) {
        // Параллельный прогон мог удалить его раньше: отказ удаления не ошибка.
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_carries_the_verb_the_time_and_the_pid() {
        assert_eq!(
            name("test", 1_730_000_000_123, 4242),
            "test-1730000000123-4242.log"
        );
        assert_eq!(
            stamp("test-1730000000123-4242.log"),
            Some((1_730_000_000_123, 4242))
        );
        // Другой pid — другое имя: параллельные прогоны в одну миллисекунду.
        assert_ne!(name("test", 5, 1), name("test", 5, 2));
    }

    #[test]
    fn only_the_exact_form_is_a_run_log() {
        for foreign in [
            "notes.log",
            "test-1-2.log.bak",
            "nextest-5-5.log",
            "test-abc-1.log",
            "test-5.log",
            "check-5-5-5.log",
            "test--5.log",
            "test-5-.log",
            "test-+5-1.log",
            "test-5-1",
            ".log",
        ] {
            assert_eq!(stamp(foreign), None, "{foreign}");
        }
        for verb in VERBS {
            assert!(stamp(&format!("{verb}-1-2.log")).is_some(), "{verb}");
        }
    }
}
