//! Привязка проверки к проверенному дереву (ADR-2026-066, работа
//! w-review-binds-tree). Запись `review!` называет коммит, который читал
//! проверяющий (`reviewed: Reviewed::Commit(CommitSha::new("…"))`), а
//! приземление засчитывает проверку, только если приземляемое дерево — дерево
//! этого коммита, с точностью до записей проверок, журнала и порождённых
//! файлов. Иначе проверка читала не то, что приземляется: `review!`, написанный
//! к раннему состоянию работы, не оправдывает код, переписанный после него.
//!
//! Почему коммит, а не хэш дерева. Коммит проверяющий видит (`git show`,
//! `git diff`), и название расхождения строится из двух деревьев: по хэшу
//! дерева путей не назвать. Цена — коммит должен существовать в репозитории
//! приземляющего (он не обязан быть предком приземляемого: перебазирование
//! меняет хэши, а сравниваются деревья, поэтому оно проверку не
//! обесценивает); коммит, которого нет (сборка мусора, мелкий клон), — отказ
//! `review-stale`, а не молчаливый пропуск.
//!
//! Что не считается расхождением (путь целиком под одним из них):
//! - `<doc>/review/` — сама запись проверки появляется после коммита, который
//!   она называет;
//! - журнал: `<doc>/journal.toml` и `<doc>/journal/` — события пишут сами
//!   команды (как и в хэше дерева, [`crate::proof::content_hash`]);
//! - порождённые DACC файлы, чью свежесть держит калитка: `AGENTS.md`,
//!   `<doc>/workspace.tsv`, `dacc.rules` и `dacc.allow` членов — они функция
//!   других путей дерева, а те остаются расхождением (см. [`crate::regen`]);
//! - порождённые файлы проекта: `derived_paths` из `dacc.toml` дерева родителя
//!   приземляемого коммита. Читается из родителя, как записи проверок, поэтому
//!   правка в самом коммите ничего не прощает, а новый путь — ручка ослабления
//!   храповика (`loosening/derived_paths.rs`).
//!
//! Предел. Перебазирование на основу, которая сдвинулась в путях вне перечня
//! (чужая работа изменила код), даёт расхождение: проверка не читала этого
//! дерева, и новая проверка называет новый коммит. Приземление судит дерево, а
//! не вину правки, и не гадает, чья она.
//!
//! Прежние записи. Поле читается как необязательное: запись без `reviewed`
//! (форма до этой работы) и `Reviewed::Unbound` — «коммит не назван» и новое
//! приземление не удовлетворяют (`review-unbound`). Работы, приземлённые до
//! этого правила, не приземляются второй раз, и их прежние проверки остаются
//! историей; работе в пути с проверкой прежней формы проверку записывают
//! заново, с названным коммитом.
//!
//! Честность. Название коммита объявлено, а не аттестовано: проверяющий мог
//! назвать коммит, которого не читал. Сравнение делает объявление явным и
//! проверяемым — то, что приземляется, равно названному, — но не доказывает
//! чтения (как идентичности профилей в [`crate::independence`]).

use crate::code::{self, Code};
use crate::config::Config;
use crate::git::{self, Repo};
use crate::record::{field_value, flat, record_fields, string_literal};
use crate::work::short;

/// Сколько расходящихся путей называть в тексте отказа.
const NAMED_PATHS: usize = 6;

/// Что запись проверки называет прочитанным.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Reviewed {
    /// Коммит, названный хэшем в записи.
    Commit(String),
    /// Коммит не назван: поля нет (запись прежней формы) или `Reviewed::Unbound`.
    Unbound,
    /// Поле есть, но не читается как `Reviewed::Commit(CommitSha::new("…"))`.
    Unreadable,
}

impl Reviewed {
    pub(crate) fn of_record(text: &str) -> Reviewed {
        let fields = record_fields(text);
        let Some(value) = field_value(&fields, "reviewed") else {
            return Reviewed::Unbound;
        };
        let value = flat(value);
        if value.ends_with("Reviewed::Unbound") {
            return Reviewed::Unbound;
        }
        if !value.contains("Reviewed::Commit(") {
            return Reviewed::Unreadable;
        }
        match string_literal(&value) {
            Some(sha) if is_sha(&sha) => Reviewed::Commit(sha),
            _ => Reviewed::Unreadable,
        }
    }
}

/// Форма `CommitSha`: от 7 до 40 строчных шестнадцатеричных знаков.
fn is_sha(text: &str) -> bool {
    (7..=40).contains(&text.len()) && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// Почему проверка не привязана к приземляемому дереву.
#[derive(Debug)]
pub(crate) enum Gap {
    /// Коммит не назван или назван нечитаемо: `review-unbound`.
    Unbound(String),
    /// Коммит назван, но деревья не сходятся или сравнить нечем: `review-stale`.
    Stale(String),
}

/// Пути, различие в которых не обесценивает проверку.
pub(crate) struct Ignored {
    reviews: String,
    journal_file: String,
    journal_dir: String,
    workspace: String,
    derived: Vec<String>,
}

impl Ignored {
    /// Перечень репозитория; порождённые пути проекта — из `dacc.toml` дерева
    /// `parent`. Нечитаемая настройка родителя пути проекта не прощает.
    pub(crate) fn of(repo: &Repo, parent: &str) -> Ignored {
        let config = &repo.config;
        Ignored {
            reviews: format!("{}/review", config.doc),
            journal_file: config.journal_file(),
            journal_dir: config.journal_dir(),
            workspace: format!("{}/{}", config.doc, crate::workspace::FILE),
            derived: Config::read_tree(&repo.root, parent)
                .map(|config| config.derived_paths)
                .unwrap_or_default(),
        }
    }

    /// Путь не считается расхождением.
    pub(crate) fn covers(&self, path: &str) -> bool {
        let under = |dir: &str| {
            path.strip_prefix(dir)
                .is_some_and(|rest| rest.starts_with('/'))
        };
        let name = path.rsplit('/').next().unwrap_or(path);
        under(&self.reviews)
            || path == self.journal_file
            || under(&self.journal_dir)
            || path == "AGENTS.md"
            || path == self.workspace
            || path == crate::rules_emit::RULES_FILE
            || name == crate::rules_emit::ALLOW_FILE
            || self
                .derived
                .iter()
                .any(|derived| path == derived || under(derived))
    }
}

/// Привязана ли проверка `text` к дереву приземляемого коммита `commit`.
pub(crate) fn judge(repo: &Repo, commit: &str, text: &str, ignored: &Ignored) -> Result<(), Gap> {
    let named = match Reviewed::of_record(text) {
        Reviewed::Commit(sha) => sha,
        Reviewed::Unbound => {
            return Err(Gap::Unbound(
                "names no commit: it has no `reviewed: Reviewed::Commit(CommitSha::new(\"<sha>\"))`, and a review of an earlier form or Reviewed::Unbound never counts for a landing"
                    .to_owned(),
            ))
        }
        Reviewed::Unreadable => {
            return Err(Gap::Unbound(
                "its `reviewed` field is not a readable Reviewed::Commit(CommitSha::new(\"<7-40 lowercase hex>\"))"
                    .to_owned(),
            ))
        }
    };
    let object = format!("{named}^{{commit}}");
    let Some(reviewed) = git::read(&repo.root, &["rev-parse", "--verify", "--quiet", &object])
    else {
        return Err(Gap::Stale(format!(
            "reads commit {named}, which is not a commit of the repository (unknown, ambiguous as an abbreviation, collected or never fetched): the landed tree cannot be compared with it"
        )));
    };
    let Some(changed) = changed_paths(repo, &reviewed, commit) else {
        return Err(Gap::Stale(format!(
            "the trees of the commit it reads ({}) and of the landing commit cannot be compared",
            short(&reviewed)
        )));
    };
    let differing: Vec<&String> = changed.iter().filter(|p| !ignored.covers(p)).collect();
    if differing.is_empty() {
        return Ok(());
    }
    Err(Gap::Stale(format!(
        "reads commit {}, and the landed tree differs from it in {} (the review records, the journal and derived files are ignored)",
        short(&reviewed),
        named_paths(&differing)
    )))
}

/// Пути, в которых деревья коммитов различаются; `None` — git не прочитал.
fn changed_paths(repo: &Repo, from: &str, to: &str) -> Option<Vec<String>> {
    let args = [
        "diff-tree",
        "-r",
        "-z",
        "--name-only",
        "--no-renames",
        from,
        to,
    ];
    let listing = git::read(&repo.root, &args)?;
    let mut paths: Vec<String> = listing
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect();
    paths.sort();
    Some(paths)
}

/// Первые пути через запятую и число остальных.
fn named_paths(paths: &[&String]) -> String {
    let mut text = paths
        .iter()
        .take(NAMED_PATHS)
        .map(|path| path.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    if paths.len() > NAMED_PATHS {
        text.push_str(&format!(" and {} more", paths.len() - NAMED_PATHS));
    }
    text
}

/// Отказ, когда ни одна независимая проверка не привязана к дереву: код — по
/// самой серьёзной причине (`review-stale`, если какая-то проверка называет
/// коммит), текст — по причине каждой, плюс проверки, не прошедшие независимость.
pub(crate) fn refusal(need: &str, gaps: &[(String, Gap)], others: &[String]) -> (Code, String) {
    let stale = gaps.iter().any(|(_, gap)| matches!(gap, Gap::Stale(_)));
    let reasons: Vec<String> = gaps
        .iter()
        .map(|(slug, gap)| match gap {
            Gap::Unbound(why) | Gap::Stale(why) => format!("{slug}: {why}"),
        })
        .collect();
    let mut text = format!(
        "{need}: no independent review of the work is bound to the landed tree: {}",
        reasons.join(" | ")
    );
    if !others.is_empty() {
        text.push_str(&format!(" (not independent: {})", others.join(" | ")));
    }
    let code = if stale {
        code::REVIEW_STALE
    } else {
        code::REVIEW_UNBOUND
    };
    (code, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(reviewed: &str) -> String {
        format!("dacc_knowledge::review!(\"v\",\n    work: crate::work::w_x,\n    {reviewed}\n    findings: &[],\n);\n")
    }

    #[test]
    fn the_field_is_optional_on_read_and_exact_when_present() {
        let sha = |text: &str| Reviewed::of_record(&record(text));
        assert_eq!(
            sha("reviewed: Reviewed::Commit(CommitSha::new(\"abc1234\")),"),
            Reviewed::Commit("abc1234".to_owned())
        );
        assert_eq!(
            sha("reviewed: Reviewed::Commit(\n CommitSha::new(\"0123456789abcdef0123456789abcdef01234567\"),\n ),"),
            Reviewed::Commit("0123456789abcdef0123456789abcdef01234567".to_owned())
        );
        // Нет поля — запись прежней формы; Unbound — осознанное «не назван».
        assert_eq!(sha(""), Reviewed::Unbound);
        assert_eq!(sha("reviewed: Reviewed::Unbound,"), Reviewed::Unbound);
        // Нечитаемое никогда не засчитывается: форма хэша та же, что у CommitSha.
        for odd in [
            "reviewed: Reviewed::Commit(CommitSha::new(\"ABC1234\")),",
            "reviewed: Reviewed::Commit(CommitSha::new(\"abc12\")),",
            "reviewed: Reviewed::Commit(CommitSha::new(\"xyz1234\")),",
            "reviewed: Reviewed::Commit(CommitSha::new(concat!(\"a\", \"bc1234\"))),",
            "reviewed: something_else,",
        ] {
            assert_eq!(sha(odd), Reviewed::Unreadable, "{odd}");
        }
        // Слова в комментарии поля не читаются.
        let commented = "// reviewed: Reviewed::Commit(CommitSha::new(\"abc1234\"))\n";
        assert_eq!(sha(commented), Reviewed::Unbound);
    }

    #[test]
    fn only_records_the_journal_and_derived_files_are_forgiven() {
        let ignored = Ignored {
            reviews: "doc/review".to_owned(),
            journal_file: "doc/journal.toml".to_owned(),
            journal_dir: "doc/journal".to_owned(),
            workspace: "doc/workspace.tsv".to_owned(),
            derived: vec!["site/src".to_owned(), "gen/schema.json".to_owned()],
        };
        for forgiven in [
            "doc/review/v-x.rs",
            "doc/journal.toml",
            "doc/journal/e-1.toml",
            "AGENTS.md",
            "doc/workspace.tsv",
            "dacc.rules",
            "crates/a/dacc.allow",
            "dacc.allow",
            "site/src/decisions/adr-1.md",
            "gen/schema.json",
        ] {
            assert!(ignored.covers(forgiven), "{forgiven}");
        }
        for counted in [
            "src/lib.rs",
            "doc/review.rs",
            "doc/reviews/v-x.rs",
            "doc/journal.tomlx",
            "doc/work/w-x.rs",
            "docs/AGENTS.md",
            "site/srcs/x.md",
            "gen/schema.json.bak",
            "dacc.toml",
        ] {
            assert!(!ignored.covers(counted), "{counted}");
        }
    }

    #[test]
    fn the_code_follows_the_most_serious_reason() {
        let gaps = |items: Vec<Gap>| -> Vec<(String, Gap)> {
            items.into_iter().map(|g| ("v-x".to_owned(), g)).collect()
        };
        let unbound = || Gap::Unbound("names no commit".to_owned());
        let stale = || Gap::Stale("differs".to_owned());
        assert_eq!(
            refusal("n", &gaps(vec![unbound()]), &[]).0,
            code::REVIEW_UNBOUND
        );
        assert_eq!(
            refusal("n", &gaps(vec![unbound(), stale()]), &[]).0,
            code::REVIEW_STALE
        );
        let (_, text) = refusal(
            "n",
            &gaps(vec![stale()]),
            &["v-y: not independent".to_owned()],
        );
        assert!(
            text.contains("v-x: differs") && text.contains("v-y: not independent"),
            "{text}"
        );
    }

    #[test]
    fn many_paths_are_named_in_part() {
        let owned: Vec<String> = (0..9).map(|n| format!("p{n}")).collect();
        let paths: Vec<&String> = owned.iter().collect();
        assert_eq!(named_paths(&paths[..2]), "p0, p1");
        assert_eq!(named_paths(&paths), "p0, p1, p2, p3, p4, p5 and 3 more");
    }
}
