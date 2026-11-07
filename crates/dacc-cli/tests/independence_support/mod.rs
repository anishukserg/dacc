//! Общие помощники сценариев независимости проверки при приземлении (работа
//! w-land-independence, ADR-2026-066): профили с разными идентичностями, работы
//! разных радиусов, захват работы автором, запись `review!` проверяющего.

#![allow(dead_code)]

use crate::common::{Run, TempRepo};
use crate::done_support::{done_repo, fold_into_root};

/// Профиль допуска с правом приземления; идентичность записана как есть.
fn admission(slug: &str, identity: &str) -> String {
    format!(
        "dacc_work::admission!(\"{slug}\",\n    identity: {identity},\n    rights: Rights {{ authorship: true, landing: true, irreversible: true, loosen: false }},\n);\n"
    )
}

fn agent(name: &str, model: &str) -> String {
    format!(
        "Identity::Agent {{ name: NonEmptyStr::new(\"{name}\"), model: NonEmptyStr::new(\"{model}\") }}"
    )
}

fn human(name: &str) -> String {
    format!("Identity::Human {{ name: NonEmptyStr::new(\"{name}\") }}")
}

/// Профили сценариев: slug и идентичность.
///
/// - `a-opus`, `a-opus2` — один агент (Claude, claude-opus-5-5) под двумя профилями;
/// - `a-twin` — другое имя агента на той же модели;
/// - `a-sonnet` — то же имя, другая модель того же поставщика;
/// - `a-mimo` — другой поставщик;
/// - `a-anna`, `a-anna2` — один человек под двумя профилями; `a-boris` — другой.
pub fn profiles() -> Vec<(&'static str, String)> {
    vec![
        ("a-opus", agent("Claude", "claude-opus-5-5")),
        ("a-opus2", agent("Claude", "claude-opus-5-5")),
        ("a-twin", agent("Близнец", "claude-opus-5-5")),
        ("a-sonnet", agent("Claude", "claude-sonnet-5-5")),
        ("a-mimo", agent("Зу", "mimo-v2.6-pro")),
        ("a-anna", human("Анна")),
        ("a-anna2", human("Анна")),
        ("a-boris", human("Борис")),
    ]
}

/// Запись работы с радиусом (`None` — без поля radius).
pub fn work_record(id: &str, radius: Option<&str>) -> String {
    let radius = radius.map_or(String::new(), |r| {
        format!("    radius: BlastRadius::{r},\n")
    });
    format!(
        "dacc_work::work!(\"{id}\",\n    title: NonEmptyStr::new(\"Работа {id}\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Decision(crate::adr::adr_001),\n    taxon: taxon!(Subsystem, Cli),\n{radius}    outcome: NonEmptyStr::new(\"Исход.\"),\n);\n"
    )
}

/// Репозиторий `done_repo` с профилями сценариев и работами `works` (id и
/// радиус) в корневом коммите. Корень — начало истории: права в нём в силе.
pub fn indep_repo(name: &str, works: &[(&str, Option<&str>)]) -> TempRepo {
    let repo = done_repo(name);
    for (slug, identity) in profiles() {
        repo.write(
            &format!("doc/admission/{slug}.rs"),
            &admission(slug, &identity),
        );
    }
    for (id, radius) in works {
        repo.write(&format!("doc/work/{id}.rs"), &work_record(id, *radius));
    }
    fold_into_root(&repo);
    repo
}

/// Событие started работы с исполнителем `author` в журнале, отдельным коммитом
/// (так захват работы остаётся в истории до приземления).
pub fn start(repo: &TempRepo, work: &str, author: &str) {
    let journal = repo.path("doc/journal.toml");
    let mut text = std::fs::read_to_string(&journal).unwrap_or_default();
    text.push_str(&format!(
        "[[events]]\nevent = \"started\"\nwork = \"{work}\"\nat = \"2026-10-10T10:00:00Z\"\nexecutor = \"{author}\"\n"
    ));
    repo.write("doc/journal.toml", &text);
    repo.commit_work("[PLAN](cli): захват работы", "w-001");
}

/// Состояния находок в записи.
pub const OPEN: &str = "FindingState::Open";
pub const RESOLVED: &str = "FindingState::Resolved { note: NonEmptyStr::new(\"Устранено.\") }";

/// Запись `review!` работы `work`; `reviewer` — выражение проверяющего,
/// `states` — состояния находок, `reviewed` — коммит, который читал проверяющий
/// (`None` — запись прежней формы без поля `reviewed`).
pub fn review_text(
    slug: &str,
    work: &str,
    reviewer: &str,
    states: &[&str],
    reviewed: Option<&str>,
) -> String {
    let findings: String = states
        .iter()
        .map(|state| {
            format!(
                "        Finding {{\n            text: NonEmptyStr::new(\"Находка.\"),\n            state: {state},\n        }},\n"
            )
        })
        .collect();
    let reviewed = reviewed.map_or(String::new(), |sha| {
        format!("    reviewed: Reviewed::Commit(CommitSha::new(\"{sha}\")),\n")
    });
    format!(
        "dacc_knowledge::review!(\"{slug}\",\n    title: NonEmptyStr::new(\"Проверка\"),\n    angle: NonEmptyStr::new(\"Угол.\"),\n    work: crate::work::{},\n    reviewer: {reviewer},\n{reviewed}    findings: &[\n{findings}    ],\n    authors: nonempty_str![\"Автор\"],\n    decided_at: dacc_core::date!(2026, 10, 10),\n);\n",
        work.replace('-', "_")
    )
}

/// `Reviewer::Profile(crate::admission::<профиль>)`.
pub fn profile_reviewer(profile: &str) -> String {
    format!(
        "Reviewer::Profile(crate::admission::{})",
        profile.replace('-', "_")
    )
}

/// Запись `review!` прежней формы (без поля `reviewed`) записана в дерево, но
/// не закоммичена.
pub fn write_review(repo: &TempRepo, slug: &str, work: &str, reviewer: &str, states: &[&str]) {
    repo.write(
        &format!("doc/review/{slug}.rs"),
        &review_text(slug, work, reviewer, states, None),
    );
}

/// Снимок рабочего дерева — коммит, который читает проверяющий: содержание
/// работы коммитится в историю ветки (приземляемая проверка называет коммит
/// истории, ADR-2026-079), и проверяющий читает его таким, какое оно есть. Дерево
/// без правок — это HEAD.
pub fn snapshot(repo: &TempRepo) -> String {
    if !repo.git(&["status", "--porcelain"]).is_empty() {
        repo.commit_work("[FEAT](cli): содержание работы", "w-001");
    }
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Висячий снимок рабочего дерева — то, что оставляет `git stash create` и что
/// `review snapshot` держит ссылкой, пока работа не приземлена: коммит вне
/// истории ветки. Проверка, называющая его, приземлиться не может.
pub fn dangling_snapshot(repo: &TempRepo) -> String {
    repo.git(&["add", "-A"]);
    let made = repo.git(&["stash", "create"]).trim().to_owned();
    repo.git(&["reset", "-q"]);
    assert_eq!(made.len(), 40, "stash create ничего не создал");
    assert_ne!(
        repo.git_code(&["merge-base", "--is-ancestor", &made, "HEAD"]),
        0,
        "снимок обязан быть вне истории"
    );
    made
}

/// Запись `review!` с проверяющим-профилем, прочитавшим коммит `sha`; отдельным
/// коммитом одного файла записи.
pub fn add_review_naming(
    repo: &TempRepo,
    slug: &str,
    work: &str,
    reviewer: &str,
    states: &[&str],
    sha: &str,
) {
    let path = format!("doc/review/{slug}.rs");
    repo.write(
        &path,
        &review_text(slug, work, &profile_reviewer(reviewer), states, Some(sha)),
    );
    commit_only(repo, &path, "[PLAN](cli): проверка работы", "w-001");
}

/// Запись `review!` с проверяющим-профилем, прочитавшим снимок рабочего дерева
/// (коммит содержания в истории); отдельным коммитом одного файла записи.
pub fn add_review(repo: &TempRepo, slug: &str, work: &str, reviewer: &str, states: &[&str]) {
    let sha = snapshot(repo);
    add_review_naming(repo, slug, work, reviewer, states, &sha);
}

/// Проверка, названная коммитом содержания `files`, и содержание, возвращённое в
/// рабочее дерево для приземляемого коммита: работам Persistent и Irreversible
/// нужен красный тест в приземляемом коммите (RedBefore), а проверка обязана
/// называть коммит истории (ADR-2026-079). Единственная форма истории, где верно
/// и то и другое: коммит содержания, его откат, запись проверки, затем содержание
/// заново в приземляемом коммите — дерево то же, родитель без содержания.
pub fn add_review_then_reapply(
    repo: &TempRepo,
    slug: &str,
    work: &str,
    reviewer: &str,
    states: &[&str],
    files: &[&str],
) {
    let content = snapshot(repo);
    repo.git(&["revert", "-n", &content]);
    repo.commit_work("[CHORE](cli): откат содержания до проверки", "w-001");
    add_review_naming(repo, slug, work, reviewer, states, &content);
    let mut args = vec!["checkout", content.as_str(), "--"];
    args.extend(files);
    repo.git(&args);
}

/// Коммит одного файла с трейлером работы; остальное в дереве не входит.
pub fn commit_only(repo: &TempRepo, path: &str, subject: &str, work: &str) {
    repo.git(&["add", "--", path]);
    let trailer = format!("Dacc-Work: {work}");
    repo.git(&["commit", "-q", "-m", subject, "-m", &trailer, "--", path]);
}

/// Приземляет `work` командой `work land` под профилем `landing`.
pub fn land_as(repo: &TempRepo, work: &str, landing: &str) -> Run {
    repo.tool_env(&["work", "land", work], &[("DACC_EXECUTOR", landing)])
}

/// Отказ с кодом причины и вердиктом `WORK REFUSED`.
pub fn assert_refused(run: &Run, code: &str) {
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains(code), "{}", run.output());
    assert!(
        run.verdict().starts_with("WORK REFUSED"),
        "{}",
        run.output()
    );
}

/// Журнал HEAD не называет работу приземлённой.
pub fn assert_not_landed(repo: &TempRepo, work: &str) {
    let journal = crate::done_support::journal_at_head(repo);
    assert!(
        !journal.contains(&format!("event = \"landed\"\nwork = \"{work}\"")),
        "{journal}"
    );
}
