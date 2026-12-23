//! Журнал использования каталога сборки (ADR-2026-086, п. «Первое», «Второе»):
//! `<каталог сборки>/dacc-sweep/used.tsv`, строки «хэш, табуляция, секунды Unix последнего использования».
//! Пополняется после каждой сборки dacc с JSON в этом каталоге — по сообщениям cargo журнала шага
//! (`compiler-artifact`, в том числе `fresh: true`, и `build-script-executed`), прочитанным тем же
//! читателем, что у digest. Пишется под замком рядом (`used.lock`, замок `crate::lock`) и заменой
//! файла: параллельный прогон не видит половины записи. Записи старше срока хранения отбрасываются.

use super::form::path_hashes;
use super::linked::bare_hashes;
use crate::cargo_json::cargo_messages;
use crate::json_read::Value;
use crate::lock::Lock;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Подкаталог каталога сборки: журнал, замок журнала и отметка последней чистки.
pub(crate) const JOURNAL_DIR: &str = "dacc-sweep";

/// Файл журнала использования в [`JOURNAL_DIR`].
pub(crate) const JOURNAL_FILE: &str = "used.tsv";

/// Замок журнала `used.lock`: ждут его считанные секунды — запись короткая.
const LOCK_WAIT: Duration = Duration::from_secs(10);

/// Хэши единиц, названные сообщениями cargo журнала: файлы `compiler-artifact` (`filenames` и
/// `executable`; бинарь и пример без хэша в имени — через [`bare_hashes`]) и каталог запуска скрипта
/// сборки из `build-script-executed.out_dir`.
pub(crate) fn used_hashes(log: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for message in cargo_messages(log) {
        match message.get("reason").and_then(Value::as_str) {
            Some("compiler-artifact") => {
                let files = message.get("filenames").and_then(Value::as_array);
                let executable = message.get("executable");
                let paths: BTreeSet<&str> = files
                    .unwrap_or_default()
                    .iter()
                    .chain(executable)
                    .filter_map(Value::as_str)
                    .collect();
                for path in paths {
                    let named = path_hashes(path);
                    if named.is_empty() {
                        found.extend(bare_hashes(&message, Path::new(path)));
                    }
                    found.extend(named);
                }
            }
            Some("build-script-executed") => {
                let out = message.get("out_dir").and_then(Value::as_str);
                found.extend(out.map(path_hashes).unwrap_or_default());
            }
            _ => {}
        }
    }
    found
}

fn folder(dir: &Path) -> PathBuf {
    dir.join(JOURNAL_DIR)
}

/// Журнал каталога: хэш → время последнего использования. Нет файла — пусто; нечитаемую строку
/// пропускает: хэш без записи судится по времени самой записи, а не по журналу.
pub(crate) fn load(dir: &Path) -> BTreeMap<String, u64> {
    let text = fs::read_to_string(folder(dir).join(JOURNAL_FILE)).unwrap_or_default();
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .filter_map(|(hash, time)| Some((hash.to_owned(), time.parse().ok()?)))
        .collect()
}

/// Дописывает хэши с временем `now` и отбрасывает записи старше `retain` секунд.
pub(crate) fn record(
    dir: &Path,
    hashes: &BTreeSet<String>,
    now: u64,
    retain: u64,
) -> Result<(), String> {
    let place = folder(dir);
    fs::create_dir_all(&place)
        .map_err(|error| format!("{} not created: {error}", place.display()))?;
    let _lock = Lock::acquire(&place.join("used.lock"), LOCK_WAIT)?;
    let mut journal = load(dir);
    for hash in hashes {
        journal.insert(hash.clone(), now);
    }
    journal.retain(|_, used| now.saturating_sub(*used) <= retain);
    let text: String = journal
        .iter()
        .map(|(hash, used)| [hash.as_str(), "\t", &used.to_string(), "\n"].concat())
        .collect();
    let file = place.join(JOURNAL_FILE);
    let staging = place.join(format!("{JOURNAL_FILE}.{}", std::process::id()));
    fs::write(&staging, text)
        .and_then(|()| fs::rename(&staging, &file))
        .map_err(|error| format!("{} not written: {error}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sweep::tests::Build;

    const A: &str = "0123456789abcdef";
    const B: &str = "fedcba9876543210";
    const C: &str = "00000000000000aa";
    const D: &str = "dddddddddddddddd";

    /// Артефакт, в том числе свежий, и запуск скрипта сборки дают хэши; прочие сообщения — нет.
    #[test]
    fn the_artifacts_fresh_ones_included_and_the_build_script_run_name_their_hashes() {
        let log = format!(
            "{{\"reason\":\"compiler-artifact\",\"filenames\":[\"/t/debug/deps/libsyn-{A}.rmeta\"],\"fresh\":true}}\n\
             {{\"reason\":\"compiler-artifact\",\"filenames\":[\"/t/debug/build/quote-{B}/build-script-build\"],\"fresh\":false}}\n\
             {{\"reason\":\"build-script-executed\",\"out_dir\":\"/t/debug/build/quote-{C}/out\"}}\n\
             {{\"reason\":\"compiler-message\",\"message\":{{\"rendered\":\"/t/debug/deps/libx-{D}.rmeta\"}}}}\n\
             {{\"reason\":\"build-finished\",\"success\":true}}\n\
             a line of text /t/debug/deps/liby-{D}.rmeta\n"
        );
        let found = used_hashes(&log);
        assert_eq!(found, [A, B, C].map(str::to_owned).into_iter().collect());
        assert!(used_hashes("").is_empty());
    }

    #[test]
    fn a_record_keeps_the_latest_time_and_drops_what_is_older_than_the_retention() {
        let scratch = Build::bare("record");
        let dir = scratch.base.clone();
        let set = |hashes: &[&str]| hashes.iter().map(|h| (*h).to_owned()).collect();
        record(&dir, &set(&[A, B]), 1_000, 500).expect("запись");
        record(&dir, &set(&[A]), 1_400, 500).expect("запись");
        let journal = load(&dir);
        assert_eq!(journal.get(A), Some(&1_400));
        assert_eq!(journal.get(B), Some(&1_000));
        // Ровно срок хранения остаётся, на секунду больше — отброшено.
        record(&dir, &set(&[C]), 1_501, 500).expect("запись");
        let journal = load(&dir);
        assert_eq!(journal.get(B), None);
        assert_eq!(journal.get(A), Some(&1_400));
        assert_eq!(journal.get(C), Some(&1_501));
        // Замок и временный файл не остаются.
        let names: Vec<_> = fs::read_dir(dir.join(JOURNAL_DIR))
            .expect("каталог")
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(names, [std::ffi::OsString::from(JOURNAL_FILE)]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_or_torn_journal_reads_as_what_it_holds() {
        let scratch = Build::bare("torn");
        let dir = scratch.base.clone();
        assert!(load(&dir).is_empty());
        fs::create_dir_all(dir.join(JOURNAL_DIR)).expect("каталог");
        fs::write(
            dir.join(JOURNAL_DIR).join(JOURNAL_FILE),
            format!("{A}\t7\nno tab here\n{B}\tNaN\n{C}\t9\n"),
        )
        .expect("файл");
        let journal = load(&dir);
        assert_eq!(journal.len(), 2);
        assert_eq!(journal.get(C), Some(&9));
        let _ = fs::remove_dir_all(&dir);
    }
}
