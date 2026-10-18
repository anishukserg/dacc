//! Окно метрик `--since` (работа w-metrics-window, заявка i-metrics-window):
//! какой отрезок истории считают показатели потока. Нужно, чтобы увидеть, что
//! изменилось после поворота процесса, — например, снизил ли `work done`
//! (решение 63) долю служебных коммитов.
//!
//! Окно задают двумя способами, и оба детерминированы — часы машины в них не
//! входят:
//!
//! - **ревизия** (`--since 2f7d917`): коммиты `<ревизия>..HEAD`, то есть
//!   строго после названного; сама ревизия в окно не входит. Ревизия — коммит
//!   истории HEAD: коммит вне неё отказом, потому что `..` вырезал бы из окна
//!   всё, что достижимо из этого коммита, а не «то, что после».
//! - **дата** (`--since 2026-10-12`): коммиты, чей день не раньше названного.
//!   День коммита — календарный день его даты коммитера в часовом поясе самого
//!   коммита (`git log --date=short`), тот же, по которому калитка судит сроки
//!   заявок ([`crate::gate::intake::date`]). Коммит, записанный в 00:30 +0900
//!   11 октября, относится к 11 октября, хотя по UTC это ещё 10-е. Отбор идёт
//!   по каждому коммиту, а не по порядку истории: дата коммитера может идти
//!   назад (перебазирование, часы разных машин).
//!
//! Форма даты строгая: ровно `ГГГГ-ММ-ДД`, существующий день. Всё, что на
//! дату не похоже, читается ревизией; похожее на дату, но негодное (`2026-13-45`),
//! — отказ `since-invalid`, а не поиск такой ветки.
//!
//! Окно подчиняет себе показатели, вычисляемые из истории: коммиты на работу,
//! долю служебных коммитов, время цикла и приземления по исполнителям. Работа
//! входит в окно приземлением: приземление — запись журнала, а время записи
//! даёт коммит, впервые внёсший её ([`super::history::journal_places`]).
//! Счётчики всего реестра (коммиты, стадии, радиусы, журнал, дрейф) и
//! показатели на HEAD (захваты, динамика долга, возраст заявок) окну не
//! подчиняются, и ответ говорит об этом сам.

use crate::code;
use crate::format::string;
use crate::gate::intake::date::{commit_day, Day};
use crate::git;
use crate::outcome::optional;
use crate::work::{usage, Refusal};
use std::collections::HashSet;
use std::path::Path;

/// Что задано в `--since`.
#[derive(Debug, PartialEq, Eq)]
enum Since {
    /// Ревизия, как её назвали, её полный хэш и день её даты коммитера.
    Rev {
        given: String,
        commit: String,
        day: Option<String>,
    },
    /// День, не раньше которого должен быть день коммита.
    Day(String),
}

/// Окно показателей потока.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Window {
    /// Граница; `None` — вся история HEAD.
    since: Option<Since>,
    /// Коммиты окна; `None` — вся история.
    members: Option<HashSet<String>>,
    /// Число коммитов окна.
    commits: usize,
}

/// Показатели, которым окно подчинено: имена текста и ключи JSON.
const APPLIES_TEXT: &str = "landings by executor, commits per work, service commits, cycle time";
const APPLIES_JSON: &str =
    "[\"landings_by_executor\",\"commits_per_work\",\"service_commits\",\"cycle_time\"]";

/// Строка о том, чему окно не подчиняется.
const NOT_APPLIED_TEXT: &str = "commits, work states, radii, journal, drift (the whole registry), claims in flight, known debt, intake age (point in time at HEAD)";

/// Форма даты: ровно `ГГГГ-ММ-ДД` из цифр.
fn date_shaped(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn invalid(given: &str, why: &str) -> Refusal {
    usage(code::SINCE_INVALID, format!("--since {given}: {why}"))
}

/// «1 commit», «3 commits».
fn commits_text(count: usize) -> String {
    format!("{count} commit{}", if count == 1 { "" } else { "s" })
}

impl Window {
    /// Вся история HEAD из `commits` коммитов.
    pub(super) fn whole(commits: usize) -> Window {
        Window {
            since: None,
            members: None,
            commits,
        }
    }

    /// Окно по значению `--since`; `None` — вся история, где `total` — число
    /// коммитов HEAD. Негодное значение — отказ `since-invalid`.
    pub(super) fn open(root: &Path, since: Option<&str>, total: usize) -> Result<Window, Refusal> {
        let Some(given) = since else {
            return Ok(Window::whole(total));
        };
        let (since, members) = if date_shaped(given) {
            let day = Day::parse(given)
                .ok_or_else(|| invalid(given, "not a calendar date (YYYY-MM-DD)"))?;
            (Since::Day(day.to_string()), days_from(root, day))
        } else {
            let commit = resolve(root, given)?;
            let day = commit_day(root, &commit).map(|day| day.to_string());
            let members = lines(root, &["rev-list", &format!("{commit}..HEAD")]);
            let since = Since::Rev {
                given: given.to_owned(),
                commit,
                day,
            };
            (since, members)
        };
        Ok(Window {
            commits: members.len(),
            since: Some(since),
            members: Some(members),
        })
    }

    /// Число коммитов окна.
    pub(super) fn commits(&self) -> usize {
        self.commits
    }

    /// Входит ли в окно коммит `commit`. `None` — коммит неизвестен
    /// (прежний файл журнала не привязан к коммиту): вся история его включает,
    /// ограниченное окно — нет.
    pub(super) fn has(&self, commit: Option<&str>) -> bool {
        match &self.members {
            None => true,
            Some(members) => commit.is_some_and(|commit| members.contains(commit)),
        }
    }

    /// Строки текстового ответа: окно и, у ограниченного, чему оно подчинено.
    pub(super) fn text(&self) -> Vec<String> {
        let commits = commits_text(self.commits);
        match &self.since {
            None => vec![format!("window: whole history, {commits}")],
            Some(Since::Day(day)) => vec![format!("window: since {day}, {commits}"), Self::scope()],
            Some(Since::Rev { commit, day, .. }) => {
                let short = commit.get(..7).unwrap_or(commit);
                let label = day
                    .as_ref()
                    .map_or_else(|| short.to_owned(), |day| format!("{short} ({day})"));
                vec![format!("window: since {label}, {commits}"), Self::scope()]
            }
        }
    }

    fn scope() -> String {
        format!("window applies to: {APPLIES_TEXT}; not to: {NOT_APPLIED_TEXT}")
    }

    /// Объект `window` поля `flow`: ключи те же у любого окна.
    pub(super) fn json(&self) -> String {
        let (mode, since, commit, day) = match &self.since {
            None => ("whole", None, None, None),
            Some(Since::Day(day)) => ("date", Some(day.as_str()), None, Some(day.as_str())),
            Some(Since::Rev { given, commit, day }) => (
                "rev",
                Some(given.as_str()),
                Some(commit.as_str()),
                day.as_deref(),
            ),
        };
        format!(
            "{{\"mode\":{},\"since\":{},\"commit\":{},\"day\":{},\"commits\":{},\"applies_to\":{APPLIES_JSON}}}",
            string(mode),
            optional(since),
            optional(commit),
            optional(day),
            self.commits,
        )
    }
}

/// Строки вывода git; git не ответил — пусто.
fn lines(root: &Path, args: &[&str]) -> HashSet<String> {
    git::read(root, args)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Коммиты истории HEAD, чей день даты коммитера не раньше `since`.
fn days_from(root: &Path, since: Day) -> HashSet<String> {
    let args = ["log", "--format=%H %cd", "--date=short", "HEAD"];
    git::read(root, &args)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (commit, day) = line.split_once(' ')?;
            (Day::parse(day)? >= since).then(|| commit.to_owned())
        })
        .collect()
}

/// Полный хэш коммита `given` из истории HEAD. Имя, похожее на параметр git,
/// и не коммит — отказ, как и коммит вне истории HEAD.
fn resolve(root: &Path, given: &str) -> Result<String, Refusal> {
    let spec = format!("{given}^{{commit}}");
    let commit = (!given.starts_with('-'))
        .then(|| git::read(root, &["rev-parse", "--verify", "--quiet", &spec]))
        .flatten()
        .filter(|commit| !commit.is_empty())
        .ok_or_else(|| invalid(given, "not a commit"))?;
    if git::succeeds(root, &["merge-base", "--is-ancestor", &commit, "HEAD"]) {
        Ok(commit)
    } else {
        Err(invalid(given, "not in the history of HEAD"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Датой читается ровно `ГГГГ-ММ-ДД`; всё прочее — ревизия.
    #[test]
    fn only_the_exact_date_form_is_a_date() {
        for date in ["2026-10-12", "2026-13-45", "0001-01-01"] {
            assert!(date_shaped(date), "{date}");
        }
        for rev in [
            "2026-10-5",
            "2026-10",
            "20261012",
            "abc1234",
            "HEAD~3",
            "",
            "-x",
        ] {
            assert!(!date_shaped(rev), "{rev}");
        }
    }

    /// Вся история включает и коммит без известного коммита записи, а
    /// ограниченное окно — только свои коммиты.
    #[test]
    fn the_whole_history_holds_everything_a_bounded_window_only_its_commits() {
        let whole = Window::whole(5);
        assert!(whole.has(Some("aaa")) && whole.has(None));
        let bounded = Window {
            since: Some(Since::Day("2026-10-10".to_owned())),
            members: Some(HashSet::from(["aaa".to_owned()])),
            commits: 1,
        };
        assert!(bounded.has(Some("aaa")));
        assert!(!bounded.has(Some("bbb")) && !bounded.has(None));
    }

    /// Текст и JSON окна из одних значений; число коммитов в единственном числе.
    #[test]
    fn the_window_prints_its_boundary_and_what_it_applies_to() {
        assert_eq!(
            Window::whole(0).text(),
            ["window: whole history, 0 commits"]
        );
        assert_eq!(
            Window::whole(7).json(),
            format!("{{\"mode\":\"whole\",\"since\":null,\"commit\":null,\"day\":null,\"commits\":7,\"applies_to\":{APPLIES_JSON}}}")
        );
        let rev = Window {
            since: Some(Since::Rev {
                given: "HEAD~2".to_owned(),
                commit: "3d55075aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
                day: Some("2026-10-12".to_owned()),
            }),
            members: Some(HashSet::new()),
            commits: 1,
        };
        assert_eq!(
            rev.text()[0],
            "window: since 3d55075 (2026-10-12), 1 commit"
        );
        assert!(rev
            .json()
            .starts_with("{\"mode\":\"rev\",\"since\":\"HEAD~2\",\"commit\":\"3d55075a"));
        assert!(rev.text()[1].starts_with("window applies to: landings by executor,"));
    }
}
