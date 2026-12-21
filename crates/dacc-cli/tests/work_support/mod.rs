//! Общие помощники сценариев команд work и slice: репозиторий с планом и
//! журналом, минимальный крейт для полного яруса калитки, коммит починки.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 9 мест на 2026-12-15")]

use crate::common::{self, Run, TempRepo};

/// Профиль допуска агента: запись `doc/admission/a-agent.rs` и её id.
pub const AGENT: (&str, &str) = (
    "a-agent",
    "dacc_work::admission!(\"a-agent\",\n    identity: Identity::Agent { name: NonEmptyStr::new(\"тест\"), model: NonEmptyStr::new(\"модель\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
);

/// Профиль допуска сопровождающего: запись `doc/admission/a-maintainer.rs` и её id.
pub const MAINTAINER: (&str, &str) = (
    "a-maintainer",
    "dacc_work::admission!(\"a-maintainer\",\n    identity: Identity::Human { name: NonEmptyStr::new(\"сопровождающий\") },\n    rights: Rights { authorship: true, landing: true, irreversible: true },\n);\n",
);

/// Исходный текст крейта-пробы «до»: значение 1.
pub const LIB_BEFORE: &str =
    "//! Probe crate for the full gate.\n\n/// Значение.\npub fn value() -> u32 {\n    1\n}\n";

/// Таксономия Cli и Work и срез s-001.
pub fn plan_base(repo: &TempRepo) {
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(1,\n    title: NonEmptyStr::new(\"Первый срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
}

/// Работа `id` в срезе s-001.
pub fn plan_work(repo: &TempRepo, id: &str, title: &str) {
    repo.write(
        &format!("doc/work/{id}.rs"),
        &format!(
            "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"{title}\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n"
        ),
    );
}

/// Работы w-001 и w-002 в срезе s-001.
pub fn plan_works(repo: &TempRepo) {
    plan_work(repo, "w-001", "Первая работа");
    plan_work(repo, "w-002", "Вторая работа");
}

/// Работа-дефект с происхождением Divergence.
pub fn defect(id: &str) -> String {
    format!(
        "dacc_work::work!(\"{id}\",\n    title: NonEmptyStr::new(\"Починка {id}\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Divergence {{ specification: crate::rfc::rfc_001, limitation: crate::limitation::l_001 }},\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход.\"),\n);\n"
    )
}

/// Репозиторий с таксономией, срезом, работами w-001 и w-002, каталогом журнала, профилем допуска
/// `profile` (он же исполнитель), файлами `files` (путь, текст) и хуком commit-msg; база
/// коммитится с трейлером w-001.
pub fn hooked_repo(name: &str, profile: (&str, &str), files: &[(&str, &str)]) -> TempRepo {
    let (id, record) = profile;
    let repo = TempRepo::new(name);
    plan_base(&repo);
    plan_works(&repo);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write(&format!("doc/admission/{id}.rs"), record);
    for (path, text) in files {
        repo.write(path, text);
    }
    repo.set_executor(id);
    repo.install_commit_msg_hook();
    repo.commit_work("[CHORE](cli): база", "w-001");
    repo
}

/// Репозиторий с крейтом `probe`, срезом, работой w-001 и двумя работами-дефектами w-003 и w-004.
pub fn two_defects_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    plan_base(&repo);
    plan_work(&repo, "w-001", "Первая работа");
    repo.write("doc/work/w-003.rs", &defect("w-003"));
    repo.write("doc/work/w-004.rs", &defect("w-004"));
    repo.write("doc/admission/a-maintainer.rs", MAINTAINER.1);
    repo.write("doc/journal/README.md", "журнал\n");
    repo.install_commit_msg_hook();
    for (path, text) in common::minimal_crate_files() {
        repo.write(path, text);
    }
    repo.write("src/lib.rs", LIB_BEFORE);
    repo.commit_work("[CHORE](cli): база", "w-001");
    repo.set_executor("a-maintainer");
    repo
}

/// Репозиторий с таксономией, срезом s-001, работами w-001 и w-002 в нём,
/// каталогом журнала и хуком commit-msg.
pub fn planned_repo(name: &str) -> TempRepo {
    planned_repo_inside(name, "")
}

/// То же в подкаталоге `parent` каталога сценария: корень дерева длиннее.
pub fn planned_repo_inside(name: &str, parent: &str) -> TempRepo {
    let repo = TempRepo::inside(name, parent);
    plan_base(&repo);
    plan_works(&repo);
    repo.write(
        "doc/invariant/i-001.rs",
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    status: InvariantStatus::Enforced(Enforced::Unrepresentable),\n    statement: NonEmptyStr::new(\"инвариант держится\"),\n    rationale: \"обоснование\",\n    enforced_by: &[crate::anchor::plan_ir],\n    tests: &[crate::anchor::plan_ir],\n);\n",
    );
    repo.write("doc/admission/a-maintainer.rs", MAINTAINER.1);
    repo.write("doc/journal/README.md", "журнал\n");
    // Файл правил качества крейта лежит в корневом коммите: его правка в коммите работы — ослабление
    // (работа w-rules-protection), а корневой коммит ничего не ослабляет.
    for (path, text) in common::minimal_crate_files() {
        if path == "deny.toml" {
            repo.write(path, text);
        }
    }
    repo.install_commit_msg_hook();
    repo.commit_work("[CHORE](cli): база", "w-001");
    // Приземление сверяется с правом landing профиля: сценарии приземляют
    // работы под профилем с полным набором прав (работа w-landing-right-enforced).
    repo.set_executor("a-maintainer");
    repo
}

/// Коммит поверх базы: корневой коммит не приземляется, у него нет родителя,
/// по дереву которого читаются права (l-admission-self-grant).
pub fn with_parent(repo: &TempRepo) {
    repo.write(
        "doc/journal/README.md",
        "журнал\n\nЖурнал ведёт инструмент.\n",
    );
    repo.commit_work("[CHORE](cli): журнал", "w-001");
}

/// Минимальный крейт пополняет корневой коммит задним числом, история после корня переносится на него:
/// сценарий сперва проверяет приземление без крейта, а новый манифест пакета без таблицы линтов в
/// истории после корня — ручка (w-rules-protection). Дерево должно быть чистым.
pub fn crate_into_root(repo: &TempRepo) {
    let branch = repo
        .git(&["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned();
    let root = repo
        .git(&["rev-list", "--max-parents=0", "HEAD"])
        .trim()
        .to_owned();
    repo.git(&["checkout", "-q", "--detach", &root]);
    let paths: Vec<&str> = common::minimal_crate_files()
        .iter()
        .map(|(path, text)| {
            repo.write(path, text);
            *path
        })
        .collect();
    let mut add = vec!["add", "--"];
    add.extend(paths);
    repo.git(&add);
    repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);
    let new_root = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.git(&["rebase", "-q", "--onto", &new_root, &root, &branch]);
}

/// Приземление собирает пробный пакет в `target/`, а новый манифест пакета без таблицы линтов — ручка
/// (w-rules-protection): `git add -A` не должен его подхватить, исключение стоит вне дерева.
pub fn ignore_probe_build(repo: &TempRepo) {
    repo.write(".git/info/exclude", "target/\n");
}

/// Коммит базы с крейтом: новый манифест пакета без таблицы линтов — ручка (w-rules-protection), а
/// приземление судит историю после корня, поэтому единственный коммит пополняется, корень не судится.
pub fn commit_base(repo: &TempRepo, subject: &str, work: &str) {
    if repo.git(&["rev-list", "--count", "HEAD"]).trim() == "1" {
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);
    } else {
        repo.commit_work(subject, work);
    }
}

/// Минимальный крейт, на котором полный ярус калитки проходит.
///
/// Новый манифест пакета без таблицы линтов — ручка (w-rules-protection), а приземление судит историю
/// после корня и корень не судит: если в репозитории один коммит, крейт пополняет его, и следующий
/// коммит теста остаётся обычным (не корневым) предметом приземления.
pub fn minimal_crate(repo: &TempRepo) {
    let paths: Vec<&str> = common::minimal_crate_files()
        .iter()
        .map(|(path, text)| {
            repo.write(path, text);
            *path
        })
        .collect();
    let single = repo.git_code(&["rev-parse", "--verify", "-q", "HEAD"]) == 0
        && repo.git(&["rev-list", "--count", "HEAD"]).trim() == "1";
    if single {
        let mut add = vec!["add", "--"];
        add.extend(paths);
        repo.git(&add);
        repo.git(&["commit", "-q", "--amend", "--no-edit", "--no-verify"]);
    }
}

/// Коммит починки w-003: библиотека получает `fixed()`, тестовый файл — тест
/// на неё; родитель без `fixed()` тест не собирает, и тот красен до починки.
pub fn fix_commit(repo: &TempRepo, subject: &str, tests: &str) {
    repo.write("tests/probe.rs", tests);
    repo.write(
        "src/lib.rs",
        "//! Probe crate for the full gate.\n\n/// Починено.\npub fn fixed() -> bool {\n    true\n}\n",
    );
    repo.commit_work(subject, "w-003");
}

pub fn state_of(repo: &TempRepo, id: &str) -> String {
    repo.tool(&["work", "state", id]).stdout
}

pub fn assert_ok(run: &Run) {
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
}

/// `commit -F <сообщение> --format json -- <пути>`.
pub fn commit_json(repo: &TempRepo, message: &str, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", message);
    let mut args = vec![
        "commit",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--format",
        "json",
        "--",
    ];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Глубокий каталог внутри каталога сценария: `levels` уровней по 50 знаков.
pub fn deep(levels: usize) -> String {
    let level = format!("level-{}", "x".repeat(50));
    vec![level; levels].join("/")
}
