//! Одобрение расширений прав историей (ADR-2026-061, работа w-admission-loosen,
//! l-admission-self-grant): право, выданное коммитом, в силе, только если этот
//! коммит приземлён профилем с правом. Иначе профиль выдал бы себе право
//! коммитом A, который ему не приземлить, и пользовался бы им в коммите B.
//!
//! Коммит приземлён, когда его покрывает приземление журнала (работа
//! w-grant-landed-by-work, ADR-2026-079): событие landed называет его хэшем; это
//! приземление `self`, внесённое им самим; либо его трейлер `Dacc-Work` называет работу
//! приземления держателем loosen, а он достижим из родителя приземляемого коммита
//! ([`crate::work_range::covers_grants`]). Ритуал решения 79 кладёт выдачу в более ранний
//! коммит работы, а приземление — в коммит одного журнала `commit = "self"`; `work land`
//! называет коммит хэшем, и работа покрыта так же.
//!
//! Слияние вносит выдачу, только если расширяет права против каждого родителя ([`introduced`]);
//! приземление судит его теми же ручками (`loosening::commit_knobs`), и право loosen
//! требуется ему, как любому коммиту с выдачей. Слияние с трейлером работы до приземления судит
//! и покрывает приземление самой работы: что оно судило, то оно и одобряет (находка 14).
//!
//! Известный пробел (работа w-merge-loosening): слияние, чьё значение равно значению одного из
//! родителей, ничего не вносит, и слияние, разрешённое в сторону, ответвлённую до снятия права
//! или ужесточения границы, возвращает снятое; трёхсторонний суд слияния — та работа.

use super::{admission, cutoff, names, Sides};
use crate::config::Config;
use crate::git::{self, Repo};
use crate::landings::{held_loosen_at_landing, Landings};
use crate::work_range;
use dacc_journal::{format, Event, Evidence, Kind, SELF_COMMIT};
use std::path::Path;

/// Расширение прав, которое никто с правом не приземлил.
pub(crate) struct Unlanded {
    pub(crate) commit: String,
    /// Работа по трейлеру `Dacc-Work` коммита; `<w-slug>`, если трейлера нет.
    pub(crate) work: String,
    pub(crate) knob: String,
    /// Коммит — слияние: у него та же работа по трейлеру, и приземление работы судит и покрывает
    /// слияния своей работы до приземления.
    pub(crate) merge: bool,
    /// Работа коммита уже приземлена в журнале: приземлять её второй раз нечем, и ни `work land`,
    /// ни `work land --commit` до коммита не дотянется.
    pub(crate) work_landed: bool,
}

/// Самое раннее в истории `at` расширение прав, не одобренное приземлением
/// (см. `access::admission::rights_in_force`). Одобрено: корневой коммит;
/// коммит не младше того, что впервые внёс событие журнала (до журнала
/// приземлять было нечем); коммит, равный каждой из границ `cutoffs` или её предок (граница
/// одна, кроме приземления работы: оно читает границу до работы и в родителе приземления, и
/// коммит должен быть предком обеих; нет границы — не одобряет ничего);
/// коммит, покрытый приземлением в журнале дерева `at` ([`covered`]). Перенос самой
/// границы — такая же выдача и одобряется так же, поэтому неприземлённый перенос
/// ничего не одобряет.
///
/// Судится каждый коммит истории `at`, тронувший записи допуска или настройку,
/// слияния тоже (`--full-history`, как у `gate::journal_through`). Слияние расширяет
/// права, только если расширяет их против каждого из родителей: что есть в одном из
/// них, слияние наследует, а коммит, внёсший это, судится сам. Поэтому слияние, чьё
/// значение равно значению одного из родителей, ничего не вносит, а правка при
/// разрешении слияния — выдача слияния.
///
/// Выдача прав профилю `profile` ограничивает только исполнителя этого
/// профиля: право чужого профиля им не используется, и отказ по нему не
/// должен мешать приземлить именно тот коммит, который такую выдачу одобряет.
/// Перенос границы касается всех профилей. `Err` — историю не прочитать:
/// гарантия не молчит там, где не может проверить.
pub(crate) fn unlanded_grant(
    repo: &Repo,
    at: &str,
    cutoffs: &[Option<String>],
    profile: Option<&str>,
    skip: &[String],
) -> Result<Option<Unlanded>, String> {
    let (dir, config) = (repo.root.as_path(), &repo.config);
    let records = format!("{}/admission/", config.doc);
    let log = git::read(
        dir,
        &[
            "log",
            "--format=%H",
            "--full-history",
            "--reverse",
            at,
            "--",
            &records,
            crate::layout::CONFIG,
        ],
    )
    .ok_or_else(|| format!("the history of {at} cannot be read"))?;
    let commits: Vec<&str> = log.lines().collect();
    if commits.is_empty() {
        return Ok(None);
    }
    let first_event = {
        let journal = journal_paths(config);
        let mut args = vec!["log", "--format=%H", "--reverse", at, "--"];
        args.extend(journal.iter().map(String::as_str));
        git::read(dir, &args).and_then(|out| out.lines().next().map(str::to_owned))
    };
    // Журнал и приземления `self` читаются, когда до них дошёл первый неодобренный иначе коммит.
    let mut landings: Option<Landings> = None;
    for commit in commits {
        // Коммиты работы, которую приземляют, судит само приземление (`skip`).
        if skip.iter().any(|own| own == commit) {
            continue;
        }
        let Some(knob) = widened(dir, commit, config, profile)? else {
            continue;
        };
        let up_to = |boundary: Option<&str>| {
            boundary.is_some_and(|boundary| {
                git::succeeds(dir, &["merge-base", "--is-ancestor", commit, boundary])
            })
        };
        // Границ может быть несколько (приземление работы читает границу до работы и в родителе
        // приземления): коммит одобрен, только если он предок каждой. Нет границы или она не
        // разрешается — не одобряет ничего.
        let approved = !cutoffs.is_empty() && cutoffs.iter().all(|cutoff| up_to(cutoff.as_deref()));
        if up_to(first_event.as_deref()) || approved {
            continue;
        }
        let landings = landings.get_or_insert_with(|| Landings::read(dir, at, config));
        if covered(repo, landings, commit) {
            continue;
        }
        let work = work_range::trailer_work(dir, commit).unwrap_or_else(|| "<w-slug>".to_owned());
        let work_landed = landings
            .events()
            .iter()
            .any(|event| matches!(event.kind, Kind::Landed { .. }) && event.subject.id() == work);
        return Ok(Some(Unlanded {
            commit: commit.to_owned(),
            work,
            knob,
            merge: git::parents(dir, commit).len() > 1,
            work_landed,
        }));
    }
    Ok(None)
}

/// Что вносит коммит работы: выдачи прав профилям и перенос границы одобренных выдач.
pub(crate) struct Own {
    pub(crate) commit: String,
    /// Профиль и право, которые коммит выдаёт ([`introduced`]).
    pub(crate) rights: Vec<(String, String)>,
    /// Коммит переносит границу вперёд.
    pub(crate) boundary: bool,
}

/// Коммиты из `commits`, которые вносят выдачу прав или перенос границы ([`introduced`]), и что
/// именно, в том же порядке. Приземление работы читает права и границу так, как если бы этих
/// коммитов не было (`landings::rights_for_landing`): их судит оно само (`land_rights`).
pub(crate) fn work_grants(repo: &Repo, commits: &[String]) -> Result<Vec<Own>, String> {
    let mut found = Vec::new();
    for commit in commits {
        let knobs = introduced(repo.root.as_path(), commit, &repo.config)?;
        let boundary = knobs.iter().any(|knob| matches!(knob, Knob::Boundary(_)));
        let rights: Vec<(String, String)> = knobs
            .iter()
            .filter_map(|knob| match knob {
                Knob::Right(grant) => Some((grant.profile.clone(), grant.right.to_owned())),
                Knob::Boundary(_) => None,
            })
            .collect();
        if boundary || !rights.is_empty() {
            found.push(Own {
                commit: commit.clone(),
                rights,
                boundary,
            });
        }
    }
    Ok(found)
}

/// Пути журнала для истории: запись и файлы событий каталога.
fn journal_paths(config: &Config) -> Vec<String> {
    vec![
        config.journal_file(),
        format!(":(glob){}/**/*.toml", config.journal_dir()),
    ]
}

/// Ручка, которой коммит расширяет права сам: перенос границы или право профиля `profile`
/// ([`introduced`]); профиль сверяется по полю ручки, а не по префиксу её текста.
fn widened(
    dir: &Path,
    commit: &str,
    config: &Config,
    profile: Option<&str>,
) -> Result<Option<String>, String> {
    Ok(introduced(dir, commit, config)?
        .iter()
        .find(|knob| match knob {
            Knob::Boundary(_) => true,
            Knob::Right(grant) => Some(grant.profile.as_str()) == profile,
        })
        .map(Knob::text))
}

/// Ручка выдачи: что именно коммит расширяет. Вид строится там, где ручка считается, и из текста
/// не разбирается: по тексту нельзя отличить профиль «a-boris: x» от профиля «a-boris».
#[derive(Clone, Debug)]
pub(super) enum Knob {
    /// Право профиля.
    Right(admission::Grant),
    /// Перенос границы одобренных выдач; текст называет прежнее и новое значение.
    Boundary(String),
}

impl Knob {
    /// Текст ручки для человека.
    pub(super) fn text(&self) -> String {
        match self {
            Knob::Right(grant) => grant.text(),
            Knob::Boundary(text) => text.clone(),
        }
    }

    /// Ручка для сравнения против разных родителей слияния: перенос границы — по новому
    /// значению ([`identity`]), право — по тексту.
    fn identity(&self) -> String {
        match self {
            Knob::Right(grant) => grant.text(),
            Knob::Boundary(text) => identity(text),
        }
    }
}

/// Расширения прав профилей и переносы границы одобренных выдач, которые коммит вносит сам.
/// Единственная функция ручек выдачи: по ней `unlanded_grant` решает, что коммит требует
/// приземления, и по ней же приземление судит право loosen (`loosening::commit_knobs` для
/// слияния) и диапазонная проверка сообщений (`loosening::problem`). Приземление, судившее
/// другие ручки, выдачу не одобряло бы.
///
/// У корневого коммита родителей нет, и расширять не с чем. Обычный коммит сравнивается со
/// своим родителем. Слияние сравнивается с каждым родителем отдельно и вносит ручку, только
/// если она расширяет права против каждого: что есть в одном из родителей, слияние наследует,
/// а коммит, внёсший это, судится сам (`--full-history`). Так слияние, которое объединяет
/// выдачи сторон, ничего не вносит, а правка при разрешении слияния — выдача слияния. Ручки
/// сравниваются по [`identity`].
pub(super) fn introduced(dir: &Path, commit: &str, config: &Config) -> Result<Vec<Knob>, String> {
    let mut sides = Vec::new();
    for parent in git::parents(dir, commit) {
        sides.push(grant_knobs(dir, commit, &parent, config)?);
    }
    let Some((first, rest)) = sides.split_first() else {
        return Ok(Vec::new());
    };
    Ok(first
        .iter()
        .filter(|knob| {
            rest.iter()
                .all(|other| other.iter().any(|same| same.identity() == knob.identity()))
        })
        .cloned()
        .collect())
}

/// Текст ручки границы без значения родителя: перенос границы называет прежнее значение (`moved (<было> →
/// <стало>)`), а у слияния оно своё против каждого родителя; ручка одна, если одно новое
/// значение.
fn identity(knob: &str) -> String {
    match knob.split_once(" moved (") {
        Some((key, moved)) => {
            let now = moved.rsplit_once(" → ").map_or(moved, |(_, now)| now);
            format!("{key} moved to {now}")
        }
        None => knob.to_owned(),
    }
}

/// Расширения прав профилей и переносы границы одобренных выдач в коммите `commit`
/// относительно его родителя `parent`; пусто — против этого родителя коммит права не
/// расширяет.
fn grant_knobs(
    dir: &Path,
    commit: &str,
    parent: &str,
    config: &Config,
) -> Result<Vec<Knob>, String> {
    let sides = Sides {
        dir,
        now: commit,
        parent,
    };
    let changed = changed_between(dir, parent, commit)?;
    let mut out: Vec<Knob> = admission::knobs(&sides, config, &changed)
        .into_iter()
        .map(Knob::Right)
        .collect();
    if changed.iter().any(|path| path == crate::layout::CONFIG) {
        // Настройка давней ревизии могла не разбираться (ключ, переименованный позже):
        // правило сторон — в `cutoff::sides`, то же, что у границы привязки ревью.
        if let Some((old, new)) = cutoff::sides(dir, parent, commit) {
            out.extend(
                cutoff::knobs(dir, &old, &new)
                    .into_iter()
                    .map(Knob::Boundary),
            );
        }
    }
    Ok(out)
}

/// Пути, которые коммит меняет против родителя `parent`: так сравнивается и слияние, у
/// которого `diff-tree` одного коммита не печатает ничего.
fn changed_between(dir: &Path, parent: &str, commit: &str) -> Result<Vec<String>, String> {
    let mut cmd = git::command(dir);
    cmd.args([
        "diff-tree",
        "--no-commit-id",
        "--name-only",
        "--no-renames",
        "-r",
        "-z",
        parent,
        commit,
    ]);
    names(cmd, commit)
}

/// Журнал покрывает коммит `commit` приземлением: событие landed называет его хэшем; это
/// приземление `self`, внесённое им самим; либо он несёт трейлер работы приземления и лежит
/// среди её коммитов до приземления, слияния с её трейлером тоже ([`work_range::covers_grants`]).
///
/// Коммиты работы покрывает лишь приземление, судившее их все: с доказательством калитки, не
/// начальное, с исполнителем, который держал loosen в правах приземления
/// ([`held_loosen_at_landing`]: права читаются без выдач и переноса границы самой работы).
/// По полям события этого не узнать:
/// приземление 1.0 имеет ту же форму, а `work_commits` судит приземление лишь с 1.1;
/// начальное судит ослабление одного приземляемого коммита, выдачи, которые оно утверждает,
/// лежат до него и одобрены границей. Такие события покрывают коммит, который называют, и
/// больше ничего. Приземляет ли работу `work done` без путей или `work land`, роли не играет.
fn covered(repo: &Repo, landings: &Landings, commit: &str) -> bool {
    let root = repo.root.as_path();
    let own = work_range::trailer_work(root, commit);
    landings.events().iter().any(|event| {
        let Kind::Landed {
            commit: named,
            evidence,
            executor,
            ..
        } = &event.kind
        else {
            return false;
        };
        if named == commit {
            return true;
        }
        let work = event.subject.id();
        // Хэш события чужой работы покрывает лишь названный коммит, он проверен выше, и git не
        // зовётся. `self` разрешается по таблице внёсших его коммитов: это дёшево.
        if named != SELF_COMMIT && own.as_deref() != Some(work) {
            return false;
        }
        let Some(landing) = landings.landing_of(root, event) else {
            return false;
        };
        if landing == commit {
            return true;
        }
        *evidence == Evidence::Gate
            && !event.bootstrap
            && work_range::covers_grants(repo, &landing, work, commit, own.as_deref())
            && executor
                .as_deref()
                .is_some_and(|executor| held_loosen_at_landing(repo, &landing, work, executor))
    })
}

/// События журнала в дереве ревизии `at`: запись `journal.toml` и файлы
/// прежнего каталога. Нечитаемая запись или файл событий не даёт; ревизии
/// без журнала — пусто. Так журнал читают и приземления в истории, и калитка
/// по диапазону коммитов (работа w-gate-landing-recheck).
pub(crate) fn journal_events(dir: &Path, at: &str, config: &Config) -> Vec<Event> {
    let mut events: Vec<Event> = Vec::new();
    let file = config.journal_file();
    if let Some(text) = git::read(dir, &["show", &format!("{at}:{file}")]) {
        if let Ok(records) = format::parse_events(&text) {
            events.extend(
                records
                    .iter()
                    .enumerate()
                    .filter_map(|(index, record)| Event::from_entry(record, index).ok()),
            );
        }
    }
    let journal = config.journal_dir();
    let listing = git::read(dir, &["ls-tree", "-r", "--name-only", at, "--", &journal]);
    for path in listing.unwrap_or_default().lines() {
        let Some(relative) = path.strip_prefix(&format!("{journal}/")) else {
            continue;
        };
        if !relative.ends_with(".toml") {
            continue;
        }
        if let Some(text) = git::read(dir, &["show", &format!("{at}:{path}")]) {
            events.extend(dacc_journal::parse_event(relative, &text).ok());
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use super::{identity, introduced};
    use crate::config::Config;
    use std::path::Path;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) -> bool {
        Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .expect("git")
            .status
            .success()
    }

    /// Перенос границы против разных родителей — одна ручка, если одно новое значение;
    /// выдача права и прочие ручки сравниваются как текст.
    #[test]
    fn a_boundary_move_is_one_knob_whatever_the_parent_value() {
        let key = "admission_approved_through";
        let from_first = format!("{key} moved (aaa → ccc)");
        let from_second = format!("{key} moved (none → ccc)");
        let elsewhere = format!("{key} moved (aaa → ddd)");
        assert_eq!(identity(&from_first), identity(&from_second));
        assert_ne!(identity(&from_first), identity(&elsewhere));
        let grant = "admission a-x: loosen granted (doc/admission/a-x.rs)";
        assert_eq!(identity(grant), grant);
    }

    /// Слияние двух веток, каждая из которых перенесла границу на своё значение: значение,
    /// которого нет ни у одного родителя, слияние вносит (ручка против каждого родителя
    /// называет другое прежнее значение, но одно новое); значение одного из родителей оно
    /// наследует.
    #[test]
    fn a_merge_moves_the_boundary_only_to_a_value_new_to_every_parent() {
        let dir = std::env::temp_dir().join(format!("dacc-grants-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("каталог");
        assert!(git(&dir, &["init", "-q"]));
        for (key, value) in [("user.name", "t"), ("user.email", "t@t")] {
            assert!(git(&dir, &["config", key, value]));
        }
        let write = |value: &str| {
            let text = format!("doctest_floor = \"0\"\nadmission_approved_through = \"{value}\"\n");
            std::fs::write(dir.join("dacc.toml"), text).expect("файл");
            assert!(git(&dir, &["add", "-A"]));
        };
        let commit = |message: &str| assert!(git(&dir, &["commit", "-q", "-m", message]));
        std::fs::write(dir.join("dacc.toml"), "doctest_floor = \"0\"\n").expect("файл");
        assert!(git(&dir, &["add", "-A"]));
        commit("корень");
        assert!(git(&dir, &["checkout", "-q", "-b", "side"]));
        write("aaaa111");
        commit("сторона");
        assert!(git(&dir, &["checkout", "-q", "-"]));
        write("bbbb222");
        commit("основная");
        let main_tip = Command::new("git")
            .current_dir(&dir)
            .args(["rev-parse", "HEAD"])
            .output()
            .expect("git");
        let main_tip = String::from_utf8_lossy(&main_tip.stdout).trim().to_owned();

        // Конфликт строки: значение, которого нет ни у одного родителя.
        assert!(!git(
            &dir,
            &["merge", "-q", "--no-ff", "--no-commit", "side"]
        ));
        write("cccc333");
        commit("слияние с новым значением");
        let config = Config::read_tree(&dir, "HEAD").expect("настройка");
        let new_value = introduced(&dir, "HEAD", &config).expect("ручки");
        assert_eq!(new_value.len(), 1, "{new_value:?}");
        assert!(new_value[0].text().ends_with("→ cccc333)"), "{new_value:?}");

        // Слияние берёт значение основной ветви: оно наследует его у родителя.
        assert!(git(&dir, &["checkout", "-q", "-b", "again", &main_tip]));
        assert!(!git(
            &dir,
            &["merge", "-q", "--no-ff", "--no-commit", "side"]
        ));
        write("bbbb222");
        commit("слияние со значением родителя");
        let inherited = introduced(&dir, "HEAD", &config).expect("ручки");
        assert!(inherited.is_empty(), "{inherited:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
