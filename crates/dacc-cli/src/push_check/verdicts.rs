//! Вердикты проверки до push: файл `.git/dacc-push-verdicts` общего каталога
//! git, строки `<sha> <версия инструмента>`. Пишет их только `push-check`;
//! хук pre-push только читает и без вердикта текущей версии отказывает. Версия
//! в строке нужна, чтобы вердикт прежнего инструмента не засчитывался новому:
//! правила проверки между версиями меняются.

use crate::layout;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Файл вердиктов репозитория: общий для всех рабочих копий.
pub(crate) fn path(common_dir: &Path) -> PathBuf {
    common_dir.join(layout::PUSH_VERDICTS)
}

/// Коммиты с вердиктом версии `version`.
pub(crate) fn read(common_dir: &Path, version: &str) -> HashSet<String> {
    let text = fs::read_to_string(path(common_dir)).unwrap_or_default();
    text.lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(_, known)| *known == version)
        .map(|(sha, _)| sha.to_owned())
        .collect()
}

/// Дописывает вердикты версии `version` для `shas`. Прежние строки, в том числе
/// других версий, остаются; запись атомарна: временный файл рядом и
/// переименование, читатель не видит половину файла.
pub(crate) fn record(common_dir: &Path, version: &str, shas: &[String]) -> io::Result<()> {
    let file = path(common_dir);
    let mut lines: Vec<String> = fs::read_to_string(&file)
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    let mut known: HashSet<String> = lines.iter().cloned().collect();
    for sha in shas {
        let line = format!("{sha} {version}");
        if known.insert(line.clone()) {
            lines.push(line);
        }
    }
    let temporary = common_dir.join(format!(
        "{}.{}.tmp",
        layout::PUSH_VERDICTS,
        std::process::id()
    ));
    let mut text = lines.join("\n");
    text.push('\n');
    fs::write(&temporary, text)?;
    fs::rename(&temporary, &file).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })
}
