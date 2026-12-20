//! Независимость проверки при приземлении (ADR-2026-066, работа
//! w-land-independence, инвариант 4: радиус задаёт требуемую независимость
//! проверки). `work land` и `work done` для радиуса, чей вид независимости выше
//! «не автор» ([`crate::independence::RADIUS_KINDS`]), требуют записи `review!`
//! этой работы, чей проверяющий — профиль, удовлетворяющий виду относительно
//! автора и приземляющего, чьё прочитанное дерево совпадает с приземляемым
//! ([`crate::review_binding`], работа w-review-binds-tree), и ни одной открытой
//! находки ни в одной проверке работы. Отказы: `review-missing`,
//! `review-not-independent`, `review-unbound`, `review-stale`,
//! `review-not-durable` ([`crate::review_durable`]), `review-open-findings`. Привязку к
//! дереву пересмотр записи, внесённой до границы `review_binding_through`, не судит
//! ([`Binding::Excused`], ADR-2026-080); команды приземления судят её всегда.
//!
//! Автор работы — исполнитель события `started` в журнале. Работа без захвата
//! (`work land`/`work done` пишут started, gate и landed разом) начинается этим
//! же приземлением, и её автор — приземляющий исполнитель. Захват прежнего
//! инструмента без исполнителя автора не называет: сравнение с автором
//! сделать нечем, и отказ говорит это, а не молча сводит автора к
//! приземляющему.
//!
//! Что читается и когда. Проверки и профили берутся из дерева родителя
//! приземляемого коммита — тем же принципом, что и права в силе
//! ([`crate::access::admission::rights_in_force`]): запись `review!` из
//! самого приземляемого коммита не считается, иначе автор написал бы себе
//! проверку тем же коммитом. Радиус — строжайший из записи работы в дереве
//! родителя и в приземляемом коммите: радиус нельзя ни понизить, ни скрыть
//! правкой записи в том же коммите. Работа без читаемого радиуса требований
//! не получает (как в остальных проверках приземления).
//!
//! Честность. Идентичности объявлены, не аттестованы (см.
//! [`crate::independence`]): проверка делает сравнения явными, а не доказывает,
//! что проверяющий — другое существо.

use crate::code;
use crate::git::{self, Repo};
use crate::independence::{self, Identity, Kind, Party, Reviewer, Role};
use crate::record::{field_slug, field_value, record_fields, strip_comments};
use crate::review_binding::{self, Gap};
use crate::work::{refused, short, Refusal};
use crate::work_context::Record;
use dacc_journal::{Journal, Stage};

/// Автор работы и откуда он известен.
pub(crate) enum Author {
    /// Исполнитель события started.
    Started(String),
    /// Работа не начата: автор — приземляющий исполнитель.
    Landing,
    /// Захват без исполнителя (событие прежнего инструмента).
    Unnamed,
}

impl Author {
    /// Автор по свёртке журнала: `stage` — стадия работы до приземления.
    pub(crate) fn of(journal: &Journal, number: &str, stage: Stage) -> Author {
        if stage == Stage::Planned {
            return Author::Landing;
        }
        journal
            .started_by
            .get(number)
            .map_or(Author::Unnamed, |profile| Author::Started(profile.clone()))
    }
}

/// Автор, разобранный для сравнения.
enum AuthorSide {
    Known { party: Party, from_landing: bool },
    Unknown,
    Unresolved(String),
}

/// Судится ли привязка ревью к дереву приземляемого коммита.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Binding {
    /// Судится: коммит существует, он в истории, деревья сходятся.
    Judged,
    /// Не судится (граница `review_binding_through`, ADR-2026-080): ни существование
    /// названного коммита, ни его место в истории, ни деревья. Остальное судится.
    Excused,
}

/// Проверка независимости приземления `commit` работы `id` исполнителем
/// `executor`; ничего не требует, когда радиус не выше «не автор».
pub(crate) fn check(
    repo: &Repo,
    id: &str,
    commit: &str,
    executor: &str,
    author: &Author,
) -> Result<(), Refusal> {
    check_with(repo, id, commit, executor, author, Binding::Judged)
}

/// То же с выбором, судится ли привязка. Команды приземления зовут [`check`]: граница
/// истории прощает только пересмотр записи, внесённой до неё (`gate::journal_through`).
pub(crate) fn check_with(
    repo: &Repo,
    id: &str,
    commit: &str,
    executor: &str,
    author: &Author,
    binding: Binding,
) -> Result<(), Refusal> {
    let parent = format!("{commit}^");
    let Some((radius, kind)) = required(repo, id, commit, &parent) else {
        return Ok(());
    };
    let reviews: Vec<(String, String)> = tree_records(repo, &parent, "review")
        .into_iter()
        .filter(|(_, text)| field_slug(text, "work").as_deref() == Some(id))
        .collect();
    let need = format!(
        "work {id} has radius {radius}, which requires {} independence",
        kind.name()
    );
    if reviews.is_empty() {
        let before = git::read(&repo.root, &["rev-parse", &parent]).unwrap_or(parent.clone());
        return Err(refused(
            code::REVIEW_MISSING,
            format!(
                "{need}: no review! of the work in the tree before the landing commit {} (a review added in the landing commit itself does not count)",
                short(before.trim())
            ),
        ));
    }
    let admission = tree_records(repo, &parent, "admission");
    let landing = party(&admission, executor);
    let author = match author {
        Author::Started(profile) => resolve(&admission, profile, false),
        Author::Landing => resolve(&admission, executor, true),
        Author::Unnamed => AuthorSide::Unknown,
    };
    let (mut rejected, mut unbound) = (Vec::new(), Vec::new());
    let ignored =
        review_binding::Ignored::landing(repo, &parent, id, declared_limitation(repo, id, &parent));
    for (slug, text) in &reviews {
        let problems = judge(kind, id, text, &admission, &author, &landing);
        if !problems.is_empty() {
            rejected.push(format!("{slug}: {}", problems.join("; ")));
            continue;
        }
        match review_binding::judge(repo, commit, text, &ignored) {
            Ok(()) => return open_findings(id, &reviews),
            Err(Gap::Stale(_) | Gap::NotDurable(_)) if binding == Binding::Excused => {
                return open_findings(id, &reviews)
            }
            Err(gap) => unbound.push((slug.clone(), gap)),
        }
    }
    if !unbound.is_empty() {
        let (code, text) = review_binding::refusal(&need, &unbound, &rejected);
        return Err(refused(code, text));
    }
    Err(refused(
        code::REVIEW_NOT_INDEPENDENT,
        format!(
            "{need}: no review of the work satisfies it: {}",
            rejected.join(" | ")
        ),
    ))
}

/// Ограничение происхождения Divergence работы `id` по записи работы в дереве `parent`; `None` —
/// происхождение другое или записи нет.
fn declared_limitation(repo: &Repo, id: &str, parent: &str) -> Option<String> {
    let path = format!("{}/{id}.rs", repo.config.work_dir());
    let text = git::read(&repo.root, &["show", &format!("{parent}:{path}")])?;
    Record::parse(&text).limitation
}

/// Профиль автора в сравнении; `from_landing` — автор взят из приземляющего.
fn resolve(admission: &[(String, String)], profile: &str, from_landing: bool) -> AuthorSide {
    match party(admission, profile) {
        Ok(party) => AuthorSide::Known {
            party,
            from_landing,
        },
        Err(why) => AuthorSide::Unresolved(why),
    }
}

/// Причины, по которым запись не удовлетворяет виду; пусто — удовлетворяет.
/// Оба сравнения (с автором и с приземляющим) исполняются всегда: отказ
/// называет каждое несостоявшееся, а не первое.
fn judge(
    kind: Kind,
    id: &str,
    text: &str,
    admission: &[(String, String)],
    author: &AuthorSide,
    landing: &Result<Party, String>,
) -> Vec<String> {
    let reviewer = match Reviewer::of_record(text) {
        Reviewer::Profile(profile) => match party(admission, &profile) {
            Ok(party) => party,
            Err(why) => return vec![format!("the reviewer: {why}")],
        },
        Reviewer::Outside => {
            return vec!["the reviewer is Reviewer::Outside, which never counts".to_owned()]
        }
        Reviewer::Unreadable => {
            return vec!["the reviewer is not a readable Reviewer::Profile(…)".to_owned()]
        }
    };
    let name = kind.name();
    let mut problems = Vec::new();
    match author {
        AuthorSide::Unknown => problems.push(format!(
            "reviewer vs author ({name}): the author is unknown: the started event of {id} names no executor"
        )),
        AuthorSide::Unresolved(why) => {
            problems.push(format!("reviewer vs author ({name}): the author: {why}"));
        }
        AuthorSide::Known { party, from_landing } => {
            if let Err(why) = independence::satisfies(kind, Role::Author, &reviewer, party) {
                let note = if *from_landing {
                    " (the author is taken from the landing executor: the work has no started event before this landing)"
                } else {
                    ""
                };
                problems.push(why + note);
            }
        }
    }
    match landing {
        Err(why) => problems.push(format!(
            "reviewer vs landing executor ({name}): the landing executor: {why}"
        )),
        Ok(landing) => {
            if let Err(why) = independence::satisfies(kind, Role::Landing, &reviewer, landing) {
                problems.push(why);
            }
        }
    }
    problems
}

/// Открытые находки в любой проверке работы — отказ, с проверкой и числом.
fn open_findings(id: &str, reviews: &[(String, String)]) -> Result<(), Refusal> {
    let open: Vec<String> = reviews
        .iter()
        .filter_map(|(slug, text)| {
            let count = open_count(text);
            (count > 0).then(|| format!("review {slug}: {count} open"))
        })
        .collect();
    if open.is_empty() {
        Ok(())
    } else {
        Err(refused(
            code::REVIEW_OPEN_FINDINGS,
            format!(
                "work {id} is not landed while its reviews hold open findings: {}",
                open.join(", ")
            ),
        ))
    }
}

/// Число открытых находок записи `review!`: находки минус решённые. Состояние
/// читается из текста вне строковых литералов, поэтому слова в тексте находки
/// состояния не меняют; находка, чьё состояние не `Resolved`, открыта.
pub(crate) fn open_count(text: &str) -> usize {
    let fields = record_fields(text);
    let Some(findings) = field_value(&fields, "findings") else {
        return 0;
    };
    let flat: String = blank_strings(&strip_comments(findings))
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let total = flat.matches("Finding{").count();
    let resolved = flat.matches("FindingState::Resolved").count();
    total
        .saturating_sub(resolved)
        .max(flat.matches("FindingState::Open").count())
}

/// Текст с опустошёнными строковыми литералами: `"…"` с экранированием и
/// сырые `r"…"`, `r#"…"#`.
fn blank_strings(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '"' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let hashes = chars[..i].iter().rev().take_while(|c| **c == '#').count();
        let raw = i > hashes
            && chars[i - hashes - 1] == 'r'
            && (i - hashes < 2
                || !(chars[i - hashes - 2].is_alphanumeric() || chars[i - hashes - 2] == '_'));
        out.push_str("\"\"");
        i += 1;
        while i < chars.len() {
            if raw
                && chars[i] == '"'
                && chars[i + 1..].iter().take_while(|c| **c == '#').count() >= hashes
            {
                i += hashes;
                break;
            }
            if !raw && chars[i] == '"' {
                break;
            }
            i += if !raw && chars[i] == '\\' { 2 } else { 1 };
        }
        i += 1;
    }
    out
}

/// Радиус и вид, которых требует работа; `None` — приземление проверки не
/// требует. Радиус — строжайший из дерева родителя и приземляемого коммита.
fn required(repo: &Repo, id: &str, commit: &str, parent: &str) -> Option<(String, Kind)> {
    let path = format!("{}/{id}.rs", repo.config.work_dir());
    let radius = [parent, commit]
        .iter()
        .filter_map(|rev| git::read(&repo.root, &["show", &format!("{rev}:{path}")]))
        .filter_map(|text| Record::parse(&text).radius)
        .filter_map(|radius| independence::rank(&radius).map(|rank| (rank, radius)))
        .max_by_key(|(rank, _)| *rank)?
        .1;
    let kind = independence::kind_for(&radius)?;
    kind.needs_review().then_some((radius, kind))
}

/// Записи каталога `<doc>/<dir>/` в дереве `at`: slug и текст.
fn tree_records(repo: &Repo, at: &str, dir: &str) -> Vec<(String, String)> {
    let prefix = format!("{}/{dir}/", repo.config.doc);
    let listing = git::read(&repo.root, &["ls-tree", "--name-only", at, "--", &prefix]);
    let mut records: Vec<(String, String)> = listing
        .unwrap_or_default()
        .lines()
        .filter_map(|path| {
            let slug = path.strip_prefix(&prefix)?.strip_suffix(".rs")?;
            let text = git::read(&repo.root, &["show", &format!("{at}:{path}")])?;
            Some((slug.to_owned(), text))
        })
        .collect();
    records.sort();
    records
}

/// Сторона сравнения по записи допуска; причина, если записи или идентичности нет.
fn party(admission: &[(String, String)], profile: &str) -> Result<Party, String> {
    let Some((_, text)) = admission.iter().find(|(slug, _)| slug == profile) else {
        return Err(format!(
            "profile {profile} has no admission record in the tree before the landing commit"
        ));
    };
    Identity::of_record(text)
        .map(|identity| Party {
            profile: profile.to_owned(),
            identity,
        })
        .ok_or_else(|| format!("the identity of profile {profile} is not readable"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn review(findings: &str) -> String {
        format!("dacc_knowledge::review!(\"v\",\n    work: crate::work::w_x,\n    findings: &[{findings}],\n);\n")
    }

    const OPEN: &str = "Finding { text: NonEmptyStr::new(\"t\"), state: FindingState::Open }";
    const DONE: &str = "Finding { text: NonEmptyStr::new(\"t\"), state: FindingState::Resolved { note: NonEmptyStr::new(\"n\") } }";

    #[test]
    fn open_findings_are_counted_from_states_not_from_words() {
        assert_eq!(open_count(&review("")), 0);
        assert_eq!(open_count(&review(DONE)), 0);
        assert_eq!(open_count(&review(OPEN)), 1);
        assert_eq!(open_count(&review(&format!("{OPEN}, {DONE}, {OPEN}"))), 2);
        // Слова в тексте находки и в комментарии состояния не меняют.
        let words = "Finding { text: NonEmptyStr::new(\"FindingState::Open Finding {\"), state: FindingState::Resolved { note: NonEmptyStr::new(\"FindingState::Open\") } }";
        assert_eq!(open_count(&review(words)), 0);
        let commented = format!("{DONE}, // Finding {{ state: FindingState::Open }}\n");
        assert_eq!(open_count(&review(&commented)), 0);
        // Состояние не Resolved — открыто, как бы оно ни было записано.
        let odd = "Finding { text: NonEmptyStr::new(\"t\"), state: Unknown }";
        assert_eq!(open_count(&review(odd)), 1);
        // Нет поля findings — нет находок.
        assert_eq!(open_count("review!(\"v\");"), 0);
    }

    #[test]
    fn strings_are_blanked_with_escapes() {
        assert_eq!(blank_strings(r#"a "x\"y" b"#), "a \"\" b");
        // Сырая строка кончается на первой кавычке с нужным числом решёток.
        assert_eq!(blank_strings("r\"a\\\" b"), "r\"\" b");
        assert_eq!(blank_strings("r#\"a\" b\"# c"), "r#\"\" c");
    }
}
