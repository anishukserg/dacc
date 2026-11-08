//! Выдача прав, приземлённая работой (работа w-grant-landed-by-work, решение 79).
//! Ритуал «содержимое закоммичено, ревью называет его, `work done` без путей»
//! кладёт выдачу права в более ранний коммит работы, а приземление — позднее
//! событие `commit = "self"` в коммите одного журнала. Выдача в силе, если её
//! коммит приземлён: назван событием landed, внёс приземление `self` либо
//! принадлежит работе, приземлённой так (трейлер `Dacc-Work`, достижим из родителя
//! приземления). Права профиля — права дерева до коммита плюс приземлённые выдачи
//! (`unlanded-grant`).

mod common;
mod done_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::{Run, TempRepo};
use done_support::*;
use independence_support::*;
use recheck_support::*;

const ADMISSION: &str = "doc/admission/a-boris.rs";
const LOOSEN: &str = "Dacc-Loosen: осознанное решение";

/// Работы: w-010 радиуса Crate приземляется ритуалом решения 79, w-011 — следующая
/// работа, которую приземляет профиль a-boris, получивший право, w-012 — чужая
/// работа и работа, приземляемая с путями, w-013 начинает журнал. Выдача до первого
/// события журнала — начало истории и одобрена без приземления, поэтому журнал
/// начат захватом w-013 раньше всех выдач.
fn repo(name: &str) -> TempRepo {
    let works = [
        ("w-010", Some("Crate")),
        ("w-011", None),
        ("w-012", None),
        ("w-013", None),
    ];
    let repo = recheck_repo(name, &works);
    start(&repo, "w-013", "a-anna");
    repo
}

/// Запись профиля a-boris с правом loosen, записана в рабочее дерево.
fn widen(repo: &TempRepo) {
    let record = std::fs::read_to_string(repo.path(ADMISSION)).expect("запись профиля");
    assert!(record.contains("loosen: false"), "{record}");
    repo.write(ADMISSION, &record.replace("loosen: false", "loosen: true"));
}

/// Коммит работы `work`: профиль a-boris получает право loosen.
fn grant(repo: &TempRepo, work: &str) -> String {
    widen(repo);
    repo.git(&["add", "--", ADMISSION]);
    let trailers = format!("Dacc-Work: {work}\n{LOOSEN}");
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): право loosen профилю",
        "-m",
        &trailers,
    ]);
    head(repo)
}

/// Коммит содержимого работы `work`: функция и тест на неё.
fn content(repo: &TempRepo, work: &str) -> String {
    feature(repo);
    repo.commit_work("[FEAT](cli): значение", work);
    head(repo)
}

/// Приземление работы `work` ритуалом решения 79: ревью называет коммит содержимого
/// `content`, `work done` без путей приземляет коммит одного журнала. Выдачу
/// приземляет a-loosener: у него есть право loosen.
fn land(repo: &TempRepo, work: &str, content: &str) -> Run {
    let slug = format!("v-{}", &work[2..]);
    add_review_naming(repo, &slug, work, "a-sonnet", &[RESOLVED], content);
    repo.tool_env(
        &["work", "done", work, "-m", "[FEAT](cli): приземление"],
        &[("DACC_EXECUTOR", "a-loosener")],
    )
}

/// Приземление работы `work`, выдающей право a-boris, вместе с содержанием:
/// `work done` с путём записи профиля, коммит приземления несёт и выдачу, и
/// `commit = "self"`.
fn land_grant_with_paths(repo: &TempRepo, work: &str) -> Run {
    widen(repo);
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): право loosen профилю",
            "--trailer",
            LOOSEN,
            "--",
            ADMISSION,
        ],
        &[("DACC_EXECUTOR", "a-loosener")],
    )
}

/// Следующая работа `work`: ослабление, которое приземляет `executor`.
fn loosen_done(repo: &TempRepo, work: &str, executor: &str) -> Run {
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): долг",
            "--trailer",
            LOOSEN,
            "--",
            "dacc.allow",
        ],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Отказ `unlanded-grant`, который называет коммит выдачи и его работу; коммита
/// нет, журнал нетронут.
fn assert_unlanded(
    repo: &TempRepo,
    run: &Run,
    grant: &str,
    work: &str,
    before: &str,
    journal: &str,
) {
    assert_refused_untouched(repo, run, before, journal);
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    assert!(run.stdout.contains(&grant[..12]), "{}", run.output());
    assert!(run.stdout.contains(work), "{}", run.output());
}

fn branch(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned()
}

/// Ветка `side` и основная ветка расходятся: сторона получает коммит `side.txt`,
/// основная — `main.txt`. Возвращает имя основной ветки, репозиторий стоит на ней.
fn diverge(repo: &TempRepo, on_side: impl FnOnce(&TempRepo)) -> String {
    let main = branch(repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    on_side(repo);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    repo.commit_work("[CHORE](cli): основная ветка", "w-001");
    main
}

/// Выдача в коммите работы, приземлённой `work done` без путей, в силе: профиль,
/// получивший право, приземляет следующую работу, и пересмотр приземлений (pre-push,
/// CI) судит её так же. До правки следующее приземление отказывало `unlanded-grant`
/// навсегда: событие называет `self`, а не коммит выдачи.
#[test]
fn a_grant_in_a_commit_of_a_work_landed_without_paths_is_in_force() {
    let repo = repo("grant-work-in-force");
    let base = head(&repo);
    grant(&repo, "w-010");
    let content = content(&repo, "w-010");
    work_support::assert_ok(&land(&repo, "w-010", &content));
    assert_eq!(
        repo.git(&["diff", "--name-only", "HEAD^", "HEAD"]).trim(),
        "doc/journal.toml",
        "приземление без путей несёт один журнал"
    );
    assert!(journal_at_head(&repo).contains("commit = \"self\""));

    let next = loosen_done(&repo, "w-011", "a-boris");
    assert!(!next.stdout.contains("unlanded-grant"), "{}", next.output());
    work_support::assert_ok(&next);
    assert_passes(&repo.tool(&["gate", "--journal-only", "--base", &base, "--at", "HEAD"]));
}

/// Выдача, которую не приземлил никто, остаётся без силы: работа приземлена, но
/// выдающий коммит лежит после приземления и из родителя приземления недостижим.
#[test]
fn a_grant_committed_after_the_landing_of_its_work_stays_unlanded() {
    let repo = repo("grant-work-after-landing");
    let content = content(&repo, "w-010");
    work_support::assert_ok(&land(&repo, "w-010", &content));
    let late = grant(&repo, "w-010");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &late, "w-010", &before, &journal);
}

/// Выдача работы, которую никто не приземлял, остаётся без силы, а приземление
/// другой работы её не одобряет.
#[test]
fn a_grant_of_a_work_that_nobody_landed_stays_unlanded() {
    let repo = repo("grant-work-never");
    let granted = grant(&repo, "w-010");
    content(&repo, "w-010");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-010", &before, &journal);
}

/// Приземлена работа с другим трейлером: выдача коммитом работы w-012 не её коммит,
/// и приземление w-010 её не одобряет.
#[test]
fn a_grant_of_another_work_is_not_landed_by_a_landed_work() {
    let repo = repo("grant-work-other");
    let other = grant(&repo, "w-012");
    let content = content(&repo, "w-010");
    work_support::assert_ok(&land(&repo, "w-010", &content));
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &other, "w-012", &before, &journal);
}

/// Приземление, восстановленное из истории, права не судило: оно покрывает коммит, который
/// называет, но не остальные коммиты своей работы.
#[test]
fn a_landing_restored_from_history_covers_only_the_commit_it_names() {
    let repo = repo("grant-work-history");
    let granted = grant(&repo, "w-010");
    let named = content(&repo, "w-010");
    let tree = tree_of(&repo, "HEAD");
    forge(
        &repo,
        &format!(
            "[[events]]\nevent = \"landed\"\nwork = \"w-010\"\n{AT}\ncommit = \"{named}\"\ntree = \"{tree}\"\nevidence = \"history\"\n"
        ),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[PLAN](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &granted, "w-010", &before, &journal);
}

/// Слияние, в котором появилось право против каждого из родителей (правка при
/// разрешении слияния), судится: его никто не приземлял. До правки `git log
/// --no-merges` слияние пропускал.
#[test]
fn a_merge_that_widens_rights_against_each_parent_is_judged() {
    let repo = repo("grant-work-merge-widens");
    diverge(&repo, |repo| {
        repo.write("side.txt", "сторона\n");
        repo.commit_work("[CHORE](cli): сторона", "w-001");
    });
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    widen(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние стороны",
        "-m",
        "Dacc-Work: w-010",
    ]);
    let merge = head(&repo);
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = loosen_done(&repo, "w-011", "a-boris");
    assert_unlanded(&repo, &run, &merge, "w-010", &before, &journal);
}

/// Слияние, которое лишь наследует приземлённую выдачу стороны, не судится: оно
/// расходится с первым родителем, но равно второму. Выдача приземлена `work done`
/// с путём записи в самом коммите стороны; слияние попадает в историю записи
/// (контроль), и приземление следующей работы проходит.
#[test]
fn a_merge_that_only_inherits_a_landed_grant_is_not_judged() {
    let repo = repo("grant-work-merge-inherits");
    diverge(&repo, |repo| {
        work_support::assert_ok(&land_grant_with_paths(repo, "w-012"));
    });
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние стороны\n\nDacc-Work: w-001",
        "side",
    ]);
    let merge = head(&repo);
    let history = repo.git(&[
        "log",
        "--full-history",
        "--format=%H",
        "--",
        "doc/admission/",
    ]);
    assert!(
        history.lines().any(|line| line == merge),
        "контроль: {history}"
    );

    let next = loosen_done(&repo, "w-011", "a-boris");
    assert!(!next.stdout.contains("unlanded-grant"), "{}", next.output());
    work_support::assert_ok(&next);
}

/// Драйвер textconv на `*.toml` сводит каждую версию журнала к одной строке, и
/// патч `git show` пустеет. Приземление `self`, внёсшее выдачу, читается без textconv.
fn textconv_toml(repo: &TempRepo) {
    let script = repo.outside("textconv.sh", "#!/bin/sh\necho converted\n");
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(&script, mode).expect("права");
    repo.write(".git/info/attributes", "*.toml diff=tx\n");
    repo.git(&["config", "diff.tx.textconv", script.to_str().expect("путь")]);
}

/// Выдача приземлена в собственном коммите приземления (`work done` с путём записи),
/// драйвер textconv прячет патч журнала: приземление `self` всё равно находится.
#[test]
fn a_textconv_driver_does_not_hide_the_self_landing_of_a_grant() {
    let repo = repo("grant-work-textconv");
    work_support::assert_ok(&land_grant_with_paths(&repo, "w-012"));
    textconv_toml(&repo);
    // Контроль: драйвер сводит обе версии журнала к одной строке, и патч пуст.
    let patch = ["show", "--format=", "-U0", "HEAD", "--", "doc/journal.toml"];
    assert!(repo.git(&patch).trim().is_empty(), "драйвер не прячет патч");
    let mut raw = patch.to_vec();
    raw.insert(1, "--no-textconv");
    assert!(repo.git(&raw).contains("+commit = \"self\""));

    let next = loosen_done(&repo, "w-011", "a-boris");
    assert!(!next.stdout.contains("unlanded-grant"), "{}", next.output());
    work_support::assert_ok(&next);
}
