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
//! приземляющего: которого нет (сборка мусора, мелкий клон), — отказ
//! `review-stale`, а не молчаливый пропуск. И он обязан лежать в истории
//! приземляемого коммита ([`crate::review_durable`], работа
//! w-review-binding-durable): висячий коммит чистый клон не получает, и
//! пересмотр приземления в `push-check` его отвергнет — `review-not-durable`.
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
//!   храповика (`loosening/derived_paths.rs`);
//! - подъём точного пола атак: `dacc.toml` приземляемого коммита отличается от
//!   `dacc.toml` проверенного только значением `doctest_floor`, и оно больше.
//!   `work done` поднимает пол сам, когда это единственный отказ калитки
//!   ([`crate::regen`]), уже после того, как проверяющий прочитал коммит с новыми
//!   атаками; подъём — ужесточение, и обесценивать проверку ему нечем. Оба файла
//!   разбираются как настройка и сравниваются по значениям, не по строкам
//!   ([`floor_only_raised`]): иной ключ, пониженный или впервые заданный пол,
//!   нечитаемый файл и правка без подъёма (комментарий, порядок строк) остаются
//!   расхождением в `dacc.toml`. Комментарий и порядок строк при подъёме смысла
//!   не несут и в сравнение не входят. В отличие от `derived_paths`, оба файла
//!   читаются из деревьев коммитов, но прощается лишь равенство всех значений,
//!   кроме подъёма, поэтому коммит не прощает себе ничего сверх него;
//! - содержимое размеченных блоков Upgrade notes в `CHANGELOG.md`: `commit` и
//!   `work done` перепорождают их из записей `upgrade!` уже после чтения
//!   проверяющим ([`crate::changelog_emit`]). Деревья равны, если в обоих
//!   заменить содержимое каждого блока пустотой, а метки оставить
//!   ([`blocks_only_differ`]): проза вне блоков остаётся проверенным текстом,
//!   снятая, сломанная или с иной версией метка — расхождение, а содержимое
//!   блока — функция записей, которые сравниваются сами. Как и у подъёма пола,
//!   оба состояния разбираются: файл, чьи метки не разобрать, расхождение;
//! - запись ограничения, которую снимает приземляемая работа: живое ограничение стало
//!   `Resolved(w)`, остальные поля те же ([`resolution`]). Коммит со снятием до посадки хук
//!   отказывает, и проверка называет коммит содержания.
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

use crate::changelog_emit;
use crate::code::{self, Code};
use crate::config::Config;
use crate::git::{self, Repo};
use crate::layout;
use crate::record::{field_value, flat, record_fields, string_literal};
use crate::review_durable;
use crate::work::short;

mod resolution;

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
    /// Коммит назван и есть, но вне истории приземляемого: `review-not-durable`.
    NotDurable(String),
}

/// Пути, различие в которых не обесценивает проверку.
pub(crate) struct Ignored {
    reviews: String,
    journal_file: String,
    journal_dir: String,
    workspace: String,
    derived: Vec<String>,
    limitations: String,
    /// Работа Divergence, чьё приземление судится, и ограничение её происхождения: запись этого
    /// ограничения со снятием прощается ([`resolution`]). У стража `commit` приземления нет,
    /// а у работы другого происхождения нет ограничения, и запись не прощается.
    landing: Option<(String, String)>,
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
            limitations: format!("{}/limitation", config.doc),
            landing: None,
        }
    }

    /// Перечень приземления работы `work`; `limitation` — ограничение её происхождения
    /// Divergence, `None` у прочих происхождений. Прощается ещё и запись этого ограничения,
    /// ставшая снятой самой работой.
    pub(crate) fn landing(
        repo: &Repo,
        parent: &str,
        work: &str,
        limitation: Option<String>,
    ) -> Ignored {
        Ignored {
            landing: limitation.map(|limitation| (work.to_owned(), limitation)),
            ..Ignored::of(repo, parent)
        }
    }

    /// Единственная запись, которую приземление может снять без обесценивания проверки: путь
    /// записи ограничения происхождения Divergence и приземляемая работа. Работа другого
    /// происхождения (Defect) записи не прощает.
    fn resolution_record(&self) -> Option<(String, &str)> {
        let (work, limitation) = self.landing.as_ref()?;
        Some((format!("{}/{limitation}.rs", self.limitations), work))
    }

    /// Путь — запись проверки: она появляется после коммита, который называет.
    pub(crate) fn is_review(&self, path: &str) -> bool {
        under(path, &self.reviews)
    }

    /// Путь не считается расхождением.
    pub(crate) fn covers(&self, path: &str) -> bool {
        let under = |dir: &str| under(path, dir);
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

/// Путь лежит в каталоге `dir`.
fn under(path: &str, dir: &str) -> bool {
    path.strip_prefix(dir)
        .is_some_and(|rest| rest.starts_with('/'))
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
    if !review_durable::in_history(repo, &reviewed, commit) {
        return Err(Gap::NotDurable(review_durable::why(&named)));
    }
    let Some(differing) = differing_paths(repo, &reviewed, commit, ignored) else {
        return Err(Gap::Stale(format!(
            "the trees of the commit it reads ({}) and of the landing commit cannot be compared",
            short(&reviewed)
        )));
    };
    if differing.is_empty() {
        return Ok(());
    }
    let differing: Vec<&String> = differing.iter().collect();
    Err(Gap::Stale(format!(
        "reads commit {}, and the landed tree differs from it in {} (the review records, the journal, derived files, a raised doctest_floor, the content of upgrade-notes blocks and the limitation record the landed work resolves are ignored)",
        short(&reviewed),
        named_paths(&differing)
    )))
}

/// Пути, которыми дерево `commit` отличается от дерева `reviewed` сверх прощённого:
/// записи проверок, журнал, порождённые файлы, подъём точного пола и содержимое блоков
/// Upgrade notes. Пусто — деревья совпадают с точностью до прощённого; `None` — git не
/// прочитал. Одно определение для привязки проверки и для стража `commit`.
pub(crate) fn differing_paths(
    repo: &Repo,
    reviewed: &str,
    commit: &str,
    ignored: &Ignored,
) -> Option<Vec<String>> {
    let mut differing = changed_paths(repo, reviewed, commit)?;
    differing.retain(|path| !ignored.covers(path));
    let mut differing = after_resolution(differing, ignored.resolution_record(), |path, work| {
        resolution::only_resolved_by(repo, reviewed, commit, path, work)
    });
    if differing.iter().any(|path| path == layout::CONFIG)
        && floor_only_raised(
            &Config::read_tree(&repo.root, reviewed),
            &Config::read_tree(&repo.root, commit),
        )
    {
        differing.retain(|path| path != layout::CONFIG);
    }
    if differing.iter().any(|path| path == changelog_emit::FILE)
        && blocks_only_differ(repo, reviewed, commit)
    {
        differing.retain(|path| path != changelog_emit::FILE);
    }
    Some(differing)
}

/// Расхождения без записи, которую снимает приземляемая работа Divergence. `resolution` — путь
/// единственной такой записи и работа ([`Ignored::resolution_record`]); `None` — работа не
/// Divergence, и прощается ничего. Запись прощается, только если `only_resolved(путь, работа)`
/// говорит, что она отличается лишь снятием; запись другого ограничения остаётся расхождением.
fn after_resolution(
    differing: Vec<String>,
    resolution: Option<(String, &str)>,
    only_resolved: impl Fn(&str, &str) -> bool,
) -> Vec<String> {
    let Some((record, work)) = resolution else {
        return differing;
    };
    differing
        .into_iter()
        .filter(|path| *path != record || !only_resolved(path, work))
        .collect()
}

/// `dacc.toml` приземляемого коммита (`landing`) отличается от `dacc.toml`
/// проверенного (`reviewed`) только подъёмом точного `doctest_floor`.
/// Нечитаемая настройка (`Err`) подъёмом не считается. Нет файла в дереве —
/// умолчания, а их пол не точный: появление `dacc.toml` с полом подъёмом не
/// считается тоже.
///
/// Сравнение — по значениям: `landing` равен `reviewed` с подставленным полом
/// `landing`. Новое поле [`Config`] попадает в сравнение само (`PartialEq`
/// выведен), а не перечнем ключей, который устарел бы молча. Побайтовое
/// сравнение «всего, кроме строки пола» тоже безопасно, но считало бы
/// расхождением комментарий и порядок строк, а разбор уже есть и строг (повтор
/// ключа и неизвестный ключ — ошибка).
pub(crate) fn floor_only_raised(
    reviewed: &Result<Config, String>,
    landing: &Result<Config, String>,
) -> bool {
    let (Ok(reviewed), Ok(landing)) = (reviewed, landing) else {
        return false;
    };
    let same_but_floor = Config {
        doctest_floor: landing.doctest_floor,
        ..reviewed.clone()
    };
    reviewed.doctest_floor_exact
        && landing.doctest_floor > reviewed.doctest_floor
        && same_but_floor == *landing
}

/// `CHANGELOG.md` коммитов `reviewed` и `landing` различается только
/// содержимым размеченных блоков. Файл читается байт в байт (`git show` без
/// обрезки); нет файла с любой стороны или метки не разобрать — расхождение.
fn blocks_only_differ(repo: &Repo, reviewed: &str, landing: &str) -> bool {
    let stripped = |rev: &str| {
        let out = git::command(&repo.root)
            .args(["show", &format!("{rev}:{}", changelog_emit::FILE)])
            .output()
            .ok()
            .filter(|out| out.status.success())?;
        changelog_emit::without_blocks(&String::from_utf8(out.stdout).ok()?)
    };
    matches!((stripped(reviewed), stripped(landing)), (Some(a), Some(b)) if a == b)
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
/// коммит, не сходящийся с деревом; затем `review-not-durable`), текст — по
/// причине каждой, плюс проверки, не прошедшие независимость.
pub(crate) fn refusal(need: &str, gaps: &[(String, Gap)], others: &[String]) -> (Code, String) {
    let any = |wanted: fn(&Gap) -> bool| gaps.iter().any(|(_, gap)| wanted(gap));
    let reasons: Vec<String> = gaps
        .iter()
        .map(|(slug, gap)| match gap {
            Gap::Unbound(why) | Gap::Stale(why) | Gap::NotDurable(why) => format!("{slug}: {why}"),
        })
        .collect();
    let mut text = format!(
        "{need}: no independent review of the work is bound to the landed tree: {}",
        reasons.join(" | ")
    );
    if !others.is_empty() {
        text.push_str(&format!(" (not independent: {})", others.join(" | ")));
    }
    let code = if any(|gap| matches!(gap, Gap::Stale(_))) {
        code::REVIEW_STALE
    } else if any(|gap| matches!(gap, Gap::NotDurable(_))) {
        code::REVIEW_NOT_DURABLE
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

    /// Прощается одна запись по происхождению Divergence: работа без ограничения в происхождении
    /// (Defect) не прощает ничего, а запись другого ограничения не та, что названа.
    #[test]
    fn only_the_limitation_of_a_divergence_origin_is_the_resolution_record() {
        let ignored = |landing: Option<(&str, &str)>| Ignored {
            reviews: "doc/review".to_owned(),
            journal_file: "doc/journal.toml".to_owned(),
            journal_dir: "doc/journal".to_owned(),
            workspace: "doc/workspace.tsv".to_owned(),
            derived: Vec::new(),
            limitations: "doc/limitation".to_owned(),
            landing: landing.map(|(work, limitation)| (work.to_owned(), limitation.to_owned())),
        };
        let divergence = ignored(Some(("w-x", "l-a")));
        assert_eq!(
            divergence.resolution_record(),
            Some(("doc/limitation/l-a.rs".to_owned(), "w-x"))
        );
        assert_ne!(
            divergence.resolution_record().map(|(path, _)| path),
            Some("doc/limitation/l-b.rs".to_owned())
        );
        assert_eq!(ignored(None).resolution_record(), None);
    }

    /// Решение о прощении: Divergence прощает только запись своего ограничения; запись другого
    /// ограничения со снятием не прощается, а работа без ограничения (Defect) не прощает ничего,
    /// даже если запись «снята» ею.
    #[test]
    fn a_divergence_forgives_only_the_record_of_its_own_limitation() {
        let differing = || {
            vec![
                "doc/limitation/l-a.rs".to_owned(),
                "doc/limitation/l-b.rs".to_owned(),
                "src/lib.rs".to_owned(),
            ]
        };
        let record = || Some(("doc/limitation/l-a.rs".to_owned(), "w-x"));
        let resolved = |_: &str, work: &str| work == "w-x";
        assert_eq!(
            after_resolution(differing(), record(), resolved),
            ["doc/limitation/l-b.rs", "src/lib.rs"]
        );
        assert_eq!(
            after_resolution(differing(), record(), |_, _| false),
            differing()
        );
        assert_eq!(after_resolution(differing(), None, resolved), differing());
    }

    /// Работа без ограничения в происхождении (Defect) через `Ignored::landing` записи не имеет.
    #[test]
    fn a_work_without_a_limitation_in_its_origin_has_no_resolution_record() {
        let repo = Repo {
            root: std::path::PathBuf::from("/nonexistent"),
            git_dir: std::path::PathBuf::from("/nonexistent/.git"),
            common_dir: std::path::PathBuf::from("/nonexistent/.git"),
            config: Config::default(),
        };
        assert_eq!(
            Ignored::landing(&repo, "HEAD", "w-x", None).resolution_record(),
            None
        );
        assert_eq!(
            Ignored::landing(&repo, "HEAD", "w-x", Some("l-a".to_owned())).resolution_record(),
            Some(("doc/limitation/l-a.rs".to_owned(), "w-x"))
        );
    }

    #[test]
    fn only_records_the_journal_and_derived_files_are_forgiven() {
        let ignored = Ignored {
            reviews: "doc/review".to_owned(),
            journal_file: "doc/journal.toml".to_owned(),
            journal_dir: "doc/journal".to_owned(),
            workspace: "doc/workspace.tsv".to_owned(),
            derived: vec!["site/src".to_owned(), "gen/schema.json".to_owned()],
            limitations: "doc/limitation".to_owned(),
            landing: None,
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

    fn exact(floor: usize) -> Config {
        Config {
            doctest_floor: floor,
            doctest_floor_exact: true,
            ..Config::default()
        }
    }

    #[test]
    fn only_a_higher_exact_floor_is_forgiven() {
        let raised = |before: Config, after: Config| floor_only_raised(&Ok(before), &Ok(after));
        assert!(raised(exact(3), exact(4)));
        assert!(raised(exact(0), exact(70)));
        // Не подъём: тот же пол, пониженный пол.
        assert!(!raised(exact(3), exact(3)));
        assert!(!raised(exact(4), exact(3)));
        // Пол не был точным: нижняя граница не ужесточается подъёмом, а ключ
        // впервые заданный — иная правка настройки.
        assert!(!raised(Config::default(), exact(25)));
        // Подъём вместе с любой иной правкой остаётся расхождением.
        for other in [
            Config {
                commit_rules: "иные правила".to_owned(),
                ..exact(4)
            },
            Config {
                derived_paths: vec!["gen".to_owned()],
                ..exact(4)
            },
            Config {
                debt_capacity: Some(9),
                ..exact(4)
            },
            Config {
                verification_capacity: 5,
                ..exact(4)
            },
            Config {
                regen_command: Some(vec!["true".to_owned()]),
                ..exact(4)
            },
        ] {
            assert!(!raised(exact(3), other.clone()), "{other:?}");
        }
        // Нечитаемая настройка с любой стороны подъёмом не считается.
        let broken = || Err("dacc.toml: unknown key `x`".to_owned());
        assert!(!floor_only_raised(&broken(), &Ok(exact(4))));
        assert!(!floor_only_raised(&Ok(exact(3)), &broken()));
        assert!(!floor_only_raised(&broken(), &broken()));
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
