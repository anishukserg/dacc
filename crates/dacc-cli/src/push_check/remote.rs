//! Удалённый репозиторий push по имени или по адресу: git отдаёт хуку pre-push
//! имя настроенного удалённого или адрес (`git push <url>`), `push-check`
//! принимает то же. Адрес приводится к настроенному удалённому по
//! `remote.<имя>.url` и `remote.<имя>.pushurl`; без такого удалённого
//! диапазон отправки не определить (его ветки отслеживания лежат под именем).

use crate::git;

/// Имена настроенных удалённых.
pub(crate) fn names(repo: &git::Repo) -> Vec<String> {
    git::read(&repo.root, &["remote"])
        .unwrap_or_default()
        .lines()
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Настроенное удалённое для `words`: первое слово — имя или адрес, остальные
/// (адрес, который хук получает вторым аргументом) — только адреса.
pub(crate) fn find(repo: &git::Repo, words: &[&str]) -> Option<String> {
    let first = words.first().filter(|word| !word.is_empty())?;
    if let Some(name) = names(repo).into_iter().find(|name| name == first) {
        return Some(name);
    }
    let entries = git::read(
        &repo.root,
        &["config", "--get-regexp", r"^remote\..+\.(url|pushurl)$"],
    )?;
    entries.lines().find_map(|entry| {
        let (key, value) = entry.split_once(' ')?;
        let name = key.strip_prefix("remote.")?;
        let name = name
            .strip_suffix(".pushurl")
            .or_else(|| name.strip_suffix(".url"))?;
        words
            .iter()
            .any(|word| !word.is_empty() && *word == value)
            .then(|| name.to_owned())
    })
}
