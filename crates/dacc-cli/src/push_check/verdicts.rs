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

/// Строки файла после заголовка `header`; `None` — заголовок файла не совпал
/// (или его нет). Нет файла — строк нет.
fn current_lines(repo: &git::Repo, header: &str) -> Option<Vec<String>> {
    let Ok(text) = fs::read_to_string(path(repo)) else {
        return Some(Vec::new());
    };
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return None;
    }
    Some(
        lines
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Коммиты и вершины с вердиктом версии `version` при списке имён сейчас.
pub(crate) fn read(repo: &git::Repo, version: &str) -> Known {
    read_for(repo, version, &names_header(repo))
}

/// То же при заголовке `header`, снятом вызывающим один раз на весь суд.
pub(crate) fn read_for(repo: &git::Repo, version: &str, header: &str) -> Known {
    let mut known = Known::default();
    let Some(lines) = current_lines(repo, header) else {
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
/// `header` — заголовок, снятый до чтения списка имён, по которому судили: запись
/// не пересчитывает его (список мог измениться за время суда — тогда вердикты
/// получат прежний заголовок и перестанут действовать). Прежние строки, в том
/// числе других версий, остаются, пока заголовок совпадает; иначе файл
/// начинается заново. Запись атомарна:
/// временный файл рядом и переименование, читатель не видит половину файла.
pub(crate) fn record(
    repo: &git::Repo,
    version: &str,
    header: &str,
    commits: &[String],
    tips: &[String],
) -> io::Result<()> {
    let mut lines = current_lines(repo, header).unwrap_or_default();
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
    let mut text = header.to_owned();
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::process::Command;

    fn repo(name: &str) -> git::Repo {
        let root = std::env::temp_dir()
            .join("dacc-cli")
            .join(format!("verdicts-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success());
        git::Repo::discover(Path::new(&root)).unwrap()
    }

    /// Заголовок пишется тот, что передан, а не пересчитанный по списку имён
    /// сейчас: список изменился за время суда, вердикты получают прежний заголовок
    /// и перестают действовать (гонка w-push-check).
    #[test]
    fn record_writes_the_header_it_is_given_not_a_fresh_one() {
        let repo = repo("header");
        let judged = names_header(&repo);
        assert_eq!(judged, "# names none");
        let info = repo.common_dir.join("info");
        fs::create_dir_all(&info).unwrap();
        fs::write(info.join(layout::EXTERNAL_NAMES), "zzname\n").unwrap();
        assert_ne!(names_header(&repo), judged);

        record(&repo, "1.0.0", &judged, &["abc".to_owned()], &[]).unwrap();
        let text = fs::read_to_string(path(&repo)).unwrap();
        assert_eq!(text, "# names none\nabc 1.0.0\n");
        // Список теперь другой: вердикты не действуют.
        assert!(read(&repo, "1.0.0").stale);
        assert!(read_for(&repo, "1.0.0", &judged).commits.contains("abc"));
        let _ = fs::remove_dir_all(&repo.root);
    }
}
