//! Начальное утверждение прав (работа w-admission-bootstrap): проект без ключа
//! `admission_approved_through` в истории приземляет одну начальную работу
//! правами из её собственного дерева — она вводит отсечку и выдаёт loosen
//! сопровождающему. Событие журнала помечено `bootstrap`. Как только ключ был
//! в истории, начальное приземление невозможно: ни снятие ключа, ни сужение
//! loosen его не открывают. Сценарии: переход с 0.6.0 (записи есть, выдачи не
//! приземлены по своему хэшу, loosen нет нигде) и с 0.5.2 (записей нет).
#![expect(clippy::assert_is_empty, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;
mod done_support;
mod work_support;

use common::{Run, TempRepo};
use done_support::*;
use work_support::*;

/// Простая работа с номером `number` в срезе s-001.
fn work(number: u32) -> String {
    format!(
        "dacc_work::work!({number},\n    title: NonEmptyStr::new(\"Работа {number}\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n"
    )
}

/// База без записи сопровождающего: корневой коммит несёт план, крейт и
/// профиль a-other (если `records`); работы w-003..w-006 запланированы (w-006 — основание
/// коммита выдачи: коммиты работы, которую приземляют, судит приземление, ADR-2026-079).
fn base(name: &str, records: bool) -> TempRepo {
    let repo = planned_repo(name);
    std::fs::remove_file(repo.path("doc/admission/a-maintainer.rs")).expect("запись убрана");
    for number in [3, 4, 5, 6] {
        repo.write(&format!("doc/work/w-00{number}.rs"), &work(number));
    }
    if records {
        repo.write("doc/admission/a-other.rs", &other(false));
    }
    minimal_crate(&repo);
    fold_into_root(&repo);
    repo
}

/// Приземление под профилем `profile`.
fn tool_as(repo: &TempRepo, profile: &str, args: &[&str]) -> Run {
    repo.tool_env(args, &[("DACC_EXECUTOR", profile)])
}

/// Простое приземление работы `work` под профилем `profile`: правка записи
/// работы как содержание.
fn plain_done(repo: &TempRepo, profile: &str, work: &str) -> Run {
    let number = &work[2..];
    let record = format!("doc/work/{work}.rs");
    repo.write(
        &record,
        &format!(
            "dacc_work::work!({n},\n    title: NonEmptyStr::new(\"Работа {n} правка\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
            n = number.trim_start_matches('0')
        ),
    );
    tool_as(
        repo,
        profile,
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): работа",
            "--",
            &record,
        ],
    )
}

/// Проект 0.6.0: записи есть, но выдача сопровождающему (коммит A) не
/// приземлена по своему хэшу — приземление записано на следующий коммит; loosen
/// нет нигде. A приземлять нечем: единственный держатель landing — a-other.
fn legacy_060(name: &str) -> TempRepo {
    let repo = base(name, true);
    with_doc_crate(&repo);
    feature(&repo);
    let run = tool_as(
        &repo,
        "a-other",
        &[
            "work",
            "done",
            "w-002",
            "-m",
            "[FEAT](cli): значение",
            "--",
            "src/lib.rs",
            "tests/value.rs",
        ],
    );
    assert_ok(&run);
    repo.write("doc/admission/a-maintainer.rs", &maintainer(false));
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): сопровождающий",
        "-m",
        "Dacc-Work: w-006\nDacc-Loosen: выдача записи",
    ]);
    repo.write("src/lib.rs", &format!("{LIB_AFTER}\n// правка\n"));
    repo.commit_work("[CHORE](cli): правка", "w-001");
    let run = tool_as(&repo, "a-other", &["work", "land", "w-001"]);
    assert_ok(&run);
    repo
}

/// Аргументы начальной работы: отсечка и loosen сопровождающему.
fn bootstrap_args<'a>(work: &'a str, file: &'a str) -> Vec<&'a str> {
    vec![
        "work",
        "done",
        work,
        "-m",
        "[CHORE](cli): начальное утверждение прав",
        "--trailer",
        "Dacc-Loosen: начальное утверждение прав",
        "--",
        "dacc.toml",
        file,
    ]
}

/// Начальная работа: отсечка на HEAD (если `with_key`) и loosen
/// сопровождающему; `work done` под профилем `profile`.
fn bootstrap(repo: &TempRepo, work: &str, profile: &str, with_key: bool) -> Run {
    let toml = if with_key {
        format!(
            "doctest_floor = \"0\"\nadmission_approved_through = \"{}\"\n",
            head(repo)
        )
    } else {
        "doctest_floor = \"0\"\n".to_owned()
    };
    repo.write("dacc.toml", &toml);
    repo.write("doc/admission/a-maintainer.rs", &maintainer(true));
    tool_as(
        repo,
        profile,
        &bootstrap_args(work, "doc/admission/a-maintainer.rs"),
    )
}

fn events_with_bootstrap(repo: &TempRepo) -> usize {
    journal_at_head(repo)
        .matches("bootstrap = \"true\"\n")
        .count()
}

/// Переход с 0.6.0: выдача A не приземлена, loosen нет нигде. До правки
/// сопровождающий не приземлял ничего (unlanded-grant); начальная работа
/// приземляется, журнал помечает gate и landed.
#[test]
fn a_060_project_lands_its_bootstrap() {
    let repo = legacy_060("bootstrap-060");
    let stuck = plain_done(&repo, "a-maintainer", "w-003");
    assert_eq!(stuck.code, 1, "{}", stuck.output());
    assert!(
        stuck.stdout.contains("unlanded-grant"),
        "{}",
        stuck.output()
    );
    repo.git(&["checkout", "--", "doc/work/w-003.rs"]);

    let run = bootstrap(&repo, "w-003", "a-maintainer", true);
    assert_ok(&run);
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    let journal = journal_at_head(&repo);
    assert_eq!(events_with_bootstrap(&repo), 2, "{journal}");
    assert!(
        journal.contains("executor = \"a-maintainer\"\n"),
        "{journal}"
    );
    // Калитка принимает пометку: коммит вводит ключ, которого в предках не было.
    let gate = repo.tool(&["gate", "--journal-only"]);
    assert_eq!(gate.code, 0, "{}", gate.output());
    // Перепроверка приземления (w-gate-landing-recheck): события новые против
    // родителя, и начальное приземление судится правами из дерева коммита.
    let content = repo.tool(&["journal", "hash", "HEAD"]).stdout;
    let gate = repo.tool(&[
        "gate",
        "--journal-only",
        "--base",
        "HEAD~1",
        "--content-hash",
        content.trim(),
    ]);
    assert_eq!(gate.code, 0, "{}", gate.output());
}

/// Строка `fix:` отказа.
fn fix_of(run: &Run) -> String {
    run.stdout
        .lines()
        .find_map(|line| line.strip_prefix("fix: "))
        .unwrap_or_default()
        .to_owned()
}

/// Пока дерево не задало `admission_approved_through`, совет об `unlanded-grant` называет начальное
/// приземление, а не приземление профилем с loosen: такого профиля нет, и приземлить выдачу нечем
/// (работа w-trial-refusals). Причина называет, чего не хватает.
#[test]
fn an_unlanded_grant_without_the_boundary_advises_the_initial_landing() {
    let repo = legacy_060("bootstrap-advice");
    let stuck = plain_done(&repo, "a-maintainer", "w-003");
    assert_eq!(stuck.code, 1, "{}", stuck.output());
    assert!(
        stuck.verdict().ends_with(
            "the rights it grants are not in force until a profile holding the right lands it; dacc.toml has never set admission_approved_through and no admission record grants loosen [unlanded-grant]"
        ),
        "{}",
        stuck.output()
    );
    assert_eq!(
        fix_of(&stuck),
        "cargo dacc show u-1-0-0-admission-approved-through  # no boundary of approved grants is set and nobody holds loosen: land one work by the initial landing, which sets it"
    );
}

/// `next` после коммита с трейлером работы не ведёт в ловушку: пока граница не задана, а выдача
/// не приземлена, `work land` откажет, и `next` называет начальное приземление; с границей, как и в
/// проекте без неприземлённых выдач, остаётся `work land`.
#[test]
fn the_next_step_names_the_initial_landing_while_the_boundary_is_unset() {
    let repo = legacy_060("bootstrap-next");
    // Содержание, а не запись плана: коммит одних записей работ основанием приземления не служит.
    let commit_w = |repo: &TempRepo, id: &str| {
        repo.write("notes.txt", &format!("{id}\n"));
        let trailer = format!("Dacc-Work: {id}");
        let run = tool_as(
            repo,
            "a-maintainer",
            &[
                "commit",
                "-m",
                "[CHORE](cli): правка",
                "-m",
                &trailer,
                "--",
                "notes.txt",
            ],
        );
        assert_eq!(run.code, 0, "{}", run.output());
        run.stdout
            .lines()
            .find(|line| line.starts_with("next: "))
            .unwrap_or_default()
            .to_owned()
    };
    assert_eq!(
        commit_w(&repo, "w-003"),
        "next: cargo dacc show u-1-0-0-admission-approved-through  # no boundary of approved grants is set and nobody holds loosen: land w-003 by the initial landing, which sets it"
    );
    // С границей возвращается обычный ритуал.
    repo.git(&["reset", "-q", "--hard", "HEAD~1"]);
    assert_ok(&bootstrap(&repo, "w-003", "a-maintainer", true));
    assert_eq!(commit_w(&repo, "w-004"), "next: cargo dacc work land w-004");
}

/// Путь commit и work land: коммит начальной работы создан обычным коммитом, а
/// приземление записано следующим коммитом на его хэш; события несут пометку.
#[test]
fn a_bootstrap_commit_is_landed_by_work_land() {
    let repo = legacy_060("bootstrap-land");
    repo.write(
        "dacc.toml",
        &format!(
            "doctest_floor = \"0\"\nadmission_approved_through = \"{}\"\n",
            head(&repo)
        ),
    );
    repo.write("doc/admission/a-maintainer.rs", &maintainer(true));
    repo.git(&["add", "-A", "--", "dacc.toml", "doc/admission"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): начальное утверждение прав",
        "-m",
        "Dacc-Work: w-003\nDacc-Loosen: начальное утверждение прав",
    ]);
    let run = tool_as(&repo, "a-maintainer", &["work", "land", "w-003"]);
    assert_ok(&run);
    assert_eq!(
        events_with_bootstrap(&repo),
        2,
        "{}",
        journal_at_head(&repo)
    );
    let gate = repo.tool(&["gate", "--journal-only"]);
    assert_eq!(gate.code, 0, "{}", gate.output());
    // Перепроверка приземления: события новые против родителя журнального коммита.
    let gate = repo.tool(&["gate", "--journal-only", "--base", "HEAD~1"]);
    assert_eq!(gate.code, 0, "{}", gate.output());
}

/// Переход с 0.5.2: записей допуска в родителе нет совсем; коммит вносит
/// профиль и ключ — и приземляется; калитка принимает исполнителя из дерева
/// самого коммита.
#[test]
fn a_052_project_without_records_lands_its_bootstrap() {
    let repo = base("bootstrap-052", false);
    assert!(repo
        .git(&[
            "ls-tree",
            "-r",
            "--name-only",
            "HEAD",
            "--",
            "doc/admission"
        ])
        .is_empty());
    let stuck = plain_done(&repo, "a-maintainer", "w-003");
    assert_eq!(stuck.code, 1, "{}", stuck.output());
    assert!(
        stuck.stdout.contains("landing-denied"),
        "{}",
        stuck.output()
    );
    repo.git(&["checkout", "--", "doc/work/w-003.rs"]);

    let run = bootstrap(&repo, "w-003", "a-maintainer", true);
    assert_ok(&run);
    assert_eq!(
        events_with_bootstrap(&repo),
        2,
        "{}",
        journal_at_head(&repo)
    );
}

/// После начальной работы правила прежние: приземление идёт обычным путём без
/// пометки, а неприземлённая выдача права себе снова отвергается.
#[test]
fn normal_rules_hold_after_the_bootstrap() {
    let repo = legacy_060("bootstrap-after");
    assert_ok(&bootstrap(&repo, "w-003", "a-maintainer", true));
    let marked = events_with_bootstrap(&repo);

    // Обычное приземление сопровождающим: права из родителя, пометки нет.
    assert_ok(&plain_done(&repo, "a-maintainer", "w-004"));
    assert_eq!(events_with_bootstrap(&repo), marked);

    // a-other выдаёт себе loosen коммитом G, который никто не приземлял.
    repo.write("doc/admission/a-other.rs", &other(true));
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): себе право",
        "-m",
        "Dacc-Work: w-001\nDacc-Loosen: выдача записи",
    ]);
    let before = head(&repo);
    let run = plain_done(&repo, "a-other", "w-005");
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    // Граница задана: причина этого не говорит. Работа w-001 приземлена, и совет не зовёт
    // приземлить её второй раз: такая команда не пройдёт.
    assert!(
        !run.stdout
            .contains("has never set admission_approved_through"),
        "{}",
        run.output()
    );
    let advice = fix_of(&run);
    assert!(
        advice.starts_with("work w-001 is landed once and no landing of it reaches this commit"),
        "{advice}"
    );
    assert!(!advice.contains("work land w-001"), "{advice}");
    assert_eq!(head(&repo), before);
}

/// Нападение: после начальной работы ключ снят, loosen сужен до пустого —
/// «ключа нет в родителе» и «loosen нигде нет» снова истинны, но ключ был в
/// истории, и начальная работа не повторяется.
#[test]
fn the_bootstrap_does_not_reopen() {
    let repo = legacy_060("bootstrap-reopen");
    assert_ok(&bootstrap(&repo, "w-003", "a-maintainer", true));
    repo.write("dacc.toml", "doctest_floor = \"0\"\n");
    repo.write("doc/admission/a-maintainer.rs", &maintainer(false));
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): ужесточение",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let before = head(&repo);
    let journal = journal_at_head(&repo);
    // a-other пробует начальную работу: ключ снова вводится, loosen ему выдан.
    repo.write(
        "dacc.toml",
        &format!("doctest_floor = \"0\"\nadmission_approved_through = \"{before}\"\n"),
    );
    repo.write("doc/admission/a-other.rs", &other(true));
    let run = tool_as(
        &repo,
        "a-other",
        &bootstrap_args("w-004", "doc/admission/a-other.rs"),
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
    assert_eq!(head(&repo), before);
    assert_eq!(journal_at_head(&repo), journal);
    assert_eq!(events_with_bootstrap(&repo), 2, "{journal}");
}

/// Начальная работа без ключа — обычная работа: права из родителя, выдача A не
/// приземлена, отказ.
#[test]
fn a_bootstrap_without_the_key_is_refused() {
    let repo = legacy_060("bootstrap-nokey");
    let before = head(&repo);
    let run = bootstrap(&repo, "w-003", "a-maintainer", false);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    assert_eq!(head(&repo), before);
    assert_eq!(events_with_bootstrap(&repo), 0);
}

/// Ключ начальной работы называет коммит этого репозитория: иначе проект
/// остался бы с нерешаемой границей и без возможности приземлять.
#[test]
fn a_bootstrap_with_an_unresolvable_key_is_refused() {
    let repo = legacy_060("bootstrap-unresolved");
    let before = head(&repo);
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\nadmission_approved_through = \"deadbeef\"\n",
    );
    repo.write("doc/admission/a-maintainer.rs", &maintainer(true));
    let run = tool_as(
        &repo,
        "a-maintainer",
        &bootstrap_args("w-003", "doc/admission/a-maintainer.rs"),
    );
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.output()
            .contains("names no commit in the history of its parent")
            && run.output().contains("[approved-through-unresolved]"),
        "{}",
        run.output()
    );
    assert_eq!(head(&repo), before);
}

/// Калитка: пометка bootstrap допустима только у приземления коммита, который
/// вводит ключ при том, что в предках его не было. Выдуманная пометка на
/// обычном коммите — отказ с кодом.
#[test]
fn the_gate_refuses_a_forged_bootstrap_mark() {
    let repo = base("bootstrap-gate", true);
    with_doc_crate(&repo);
    // Крейт документов пополнил корень: приземляется обычный, не корневой коммит.
    repo.commit_work("[CHORE](cli): обычный коммит", "w-001");
    let commit = head(&repo);
    let tree = repo
        .tool(&["journal", "hash", "HEAD"])
        .stdout
        .trim()
        .to_owned();
    let at = "at = \"2026-10-10T10:00:00Z\"";
    let journal = |mark: &str| {
        format!(
            "[[events]]\nevent = \"started\"\nwork = \"w-001\"\n{at}\n[[events]]\nevent = \"gate\"\nwork = \"w-001\"\n{at}\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\nexecutor = \"a-other\"\n{mark}[[events]]\nevent = \"landed\"\nwork = \"w-001\"\n{at}\ncommit = \"{commit}\"\ntree = \"{tree}\"\nexecutor = \"a-other\"\n{mark}"
        )
    };
    repo.write("doc/journal.toml", &journal(""));
    let run = repo.tool(&["gate", "--journal-only"]);
    assert_eq!(run.code, 0, "{}", run.output());
    repo.write("doc/journal.toml", &journal("bootstrap = \"true\"\n"));
    let run = repo.tool(&["gate", "--journal-only"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().contains("[bootstrap-unjustified]"),
        "{}",
        run.output()
    );
}
