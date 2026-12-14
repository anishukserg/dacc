//! Вердикты проверки до push: файл `.git/dacc-push-verdicts` общего каталога
//! git. Пишет их только `push-check`; хук pre-push только читает и без вердикта
//! текущей версии отказывает. Версия в строке нужна, чтобы вердикт прежнего
//! инструмента не засчитывался новому: правила проверки между версиями меняются.
//!
//! Первая строка — заголовок `# names <хэш>`: хэш списка внешних имён
//! (`git hash-object`, `none` — списка нет или он пуст); сами имена в файл не
//! попадают. Смена списка делает прежние вердикты недействительными: вердикт
//! был дан без этих имён. Дальше строки `<sha> <версия>` — коммит прошёл
//! сообщения, журнал и имена, и `<sha> <версия> tip` — по дереву этого коммита
//! прошёл cargo-deny. Хук (`.githooks/pre-push`) читает тот же формат на sh.

use crate::{git, layout};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::PathBuf;

/// Что известно: коммиты и вершины с вердиктом версии.
#[derive(Default)]
pub(crate) struct Known {
    pub commits: HashSet<String>,
    pub tips: HashSet<String>,
    /// Файл есть, но дан для другого списка внешних имён: вердикты не в счёт.
    pub stale: bool,
}

/// Файл вердиктов репозитория: общий для всех рабочих копий.
fn path(repo: &git::Repo) -> PathBuf {
    repo.common_dir.join(layout::PUSH_VERDICTS)
}

/// Заголовок файла для списка внешних имён репозитория сейчас.
pub(crate) fn names_header(repo: &git::Repo) -> String {
    let list = repo.common_dir.join("info").join(layout::EXTERNAL_NAMES);
    let hash = if fs::metadata(&list).is_ok_and(|meta| meta.len() > 0) {
        git::read(
            &repo.root,
            &["hash-object", "--no-filters", &list.to_string_lossy()],
        )
        .unwrap_or_else(|| "unreadable".to_owned())
    } else {
        "none".to_owned()
    };
    format!("# names {hash}")
}

/// Строки файла после заголовка; `None` — заголовок файла не совпал со списком
/// имён (или у файла нет заголовка). Нет файла — строк нет.
fn current_lines(repo: &git::Repo) -> Option<Vec<String>> {
    let Ok(text) = fs::read_to_string(path(repo)) else {
        return Some(Vec::new());
    };
    let mut lines = text.lines();
    if lines.next() != Some(names_header(repo).as_str()) {
        return None;
    }
    Some(
        lines
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Коммиты и вершины с вердиктом версии `version`.
pub(crate) fn read(repo: &git::Repo, version: &str) -> Known {
    let mut known = Known::default();
    let Some(lines) = current_lines(repo) else {
        known.stale = true;
        return known;
    };
    for line in lines {
        match line.split(' ').collect::<Vec<_>>().as_slice() {
            [sha, found] if *found == version => {
                known.commits.insert((*sha).to_owned());
            }
            [sha, found, "tip"] if *found == version => {
                known.tips.insert((*sha).to_owned());
            }
            _ => {}
        }
    }
    known
}

/// Дописывает вердикты версии `version`: `commits` — коммитам, `tips` — вершинам.
/// Прежние строки, в том числе других версий, остаются, пока заголовок
/// совпадает со списком имён; иначе файл начинается заново. Запись атомарна:
/// временный файл рядом и переименование, читатель не видит половину файла.
pub(crate) fn record(
    repo: &git::Repo,
    version: &str,
    commits: &[String],
    tips: &[String],
) -> io::Result<()> {
    let mut lines = current_lines(repo).unwrap_or_default();
    let mut known: HashSet<String> = lines.iter().cloned().collect();
    let new = commits
        .iter()
        .map(|sha| format!("{sha} {version}"))
        .chain(tips.iter().map(|sha| format!("{sha} {version} tip")));
    for line in new {
        if known.insert(line.clone()) {
            lines.push(line);
        }
    }
    let temporary = repo.common_dir.join(format!(
        "{}.{}.tmp",
        layout::PUSH_VERDICTS,
        std::process::id()
    ));
    let mut text = names_header(repo);
    for line in &lines {
        text.push('\n');
        text.push_str(line);
    }
    text.push('\n');
    fs::write(&temporary, text)?;
    fs::rename(&temporary, path(repo)).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })
}
