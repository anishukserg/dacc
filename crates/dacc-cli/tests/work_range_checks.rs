//! Проверки приземления судят коммиты работы, а не один коммит приземления
//! (ADR-2026-079, работа w-review-binding-durable). Ритуал «содержимое
//! закоммичено, ревью называет его, `work done` без путей» оставляет приземляемому
//! коммиту журнал, поэтому право loosen, подпись ослабления и доказательство
//! RedBefore берутся по коммитам, достижимым из родителя приземляемого с
//! трейлером `Dacc-Work: <работа>`, и по самому приземляемому. Чужие коммиты между
//! ними — плановые, записи ревью — этой работой не судятся.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;
mod done_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::{Run, TempRepo};
use done_support::*;
use independence_support::*;
use recheck_support::*;

fn done_as(repo: &TempRepo, executor: &str, work: &str) -> Run {
    repo.tool_env(
        &["work", "done", work, "-m", "[CHORE](cli): приземление"],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Ослабление в коммите содержимого, а приземляемый коммит — один журнал:
/// профиль без права loosen не приземляет (до правки приземление проходило), с
/// правом — приземляет.
#[test]
fn a_loosening_in_an_earlier_commit_of_the_work_needs_the_loosen_right() {
    let repo = recheck_repo("range-loosen-denied", &[]);
    loosening_commit(&repo, "w-002");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_as(&repo, "a-plain", "w-002");
    assert_refused(&run, "loosen-denied");
    assert!(run.stdout.contains("a-plain"), "{}", run.output());
    assert!(run.stdout.contains("src/big.rs"), "{}", run.output());
    assert_refused_untouched(&repo, &run, &before, &journal);

    work_support::assert_ok(&done_as(&repo, "a-loosener", "w-002"));
}

/// Подпись стоит на коммите, который ослабляет: настройка требует её, и
/// неподписанный коммит содержимого отказывает даже профилю с правом.
#[test]
fn the_signature_of_a_loosening_is_required_on_the_commit_that_loosens() {
    let repo = indep_repo("range-loosen-unsigned", &[]);
    repo.write(
        "dacc.toml",
        "doctest_floor = \"0\"\nloosen_requires_signature = \"true\"\n",
    );
    fold_into_root(&repo);
    let loosening = loosening_commit(&repo, "w-002");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_as(&repo, "a-loosener", "w-002");
    assert_refused(&run, "loosen-unsigned");
    assert!(run.stdout.contains(&loosening[..12]), "{}", run.output());
    assert_refused_untouched(&repo, &run, &before, &journal);
}

/// Пересмотр (pre-push, CI) судит ту же работу: приземление, записанное в журнал
/// за коммитом без ослабления, называет ослабление коммита работы.
#[test]
fn the_range_recheck_names_a_loosening_of_an_earlier_commit_of_the_work() {
    let repo = recheck_repo("range-loosen-recheck", &[]);
    let base = head(&repo);
    loosening_commit(&repo, "w-002");
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[CHORE](cli): приземляемый коммит",
        "-m",
        "Dacc-Work: w-002",
    ]);
    let (commit, tree) = (head(&repo), tree_of(&repo, "HEAD"));
    let landed = |executor: &str| {
        forge(
            &repo,
            &events("w-002", executor, &commit, &tree, Some(executor)),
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
        repo.tool(&["gate", "--journal-only", "--base", &base, "--at", "HEAD"])
    };

    let run = landed("a-plain");
    assert_rechecked(&run, "loosen-denied");
    assert!(run.stdout.contains("src/big.rs"), "{}", run.output());
    repo.git(&["reset", "-q", "--hard", "HEAD^"]);
    assert_passes(&landed("a-loosener"));
}

/// Работа-дефект w-050 радиуса Crate; красный тест падает по утверждению, а не
/// сборкой: `answer()` до правки возвращает 0.
fn defect(name: &str) -> TempRepo {
    let repo = indep_repo(name, &[]);
    repo.write(
        "doc/work/w-050.rs",
        "dacc_work::work!(\"w-050\",\n    title: NonEmptyStr::new(\"Починка w-050\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_001, violated: NonEmptyStr::new(\"ответ должен быть единицей\") },\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Crate,\n    outcome: NonEmptyStr::new(\"Исход починки.\"),\n);\n",
    );
    repo.write("src/lib.rs", &answer(0));
    fold_into_root(&repo);
    repo
}

fn answer(value: u32) -> String {
    format!(
        "//! Probe crate for the full gate.\n\n/// Ответ.\npub fn answer() -> u32 {{\n    {value}\n}}\n"
    )
}

const RED: &str = "#[test]\nfn answer_is_one() {\n    assert_eq!(probe::answer(), 1);\n}\n";
const GREEN: &str = "#[test]\nfn answer_is_a_number() {\n    let _ = probe::answer();\n}\n";

fn commit(repo: &TempRepo, subject: &str) -> String {
    repo.commit_work(subject, "w-050");
    head(repo)
}

fn land(repo: &TempRepo, commit: &str) -> Run {
    add_review_naming(repo, "v-001", "w-050", "a-sonnet", &[RESOLVED], commit);
    repo.tool_env(
        &["work", "done", "w-050", "-m", "[FIX](cli): починка"],
        &[("DACC_EXECUTOR", "a-anna")],
    )
}

/// Красный тест в первом коммите работы, второй коммит его удалил: в дереве
/// приземления теста нет, доказательства нет (до правки находился тест первого
/// коммита, и работа приземлялась с пустым итогом).
#[test]
fn a_red_test_that_a_later_commit_of_the_work_removed_proves_nothing() {
    let repo = defect("range-red-removed");
    repo.write("tests/answer.rs", RED);
    commit(&repo, "[TEST](cli): красный тест");
    repo.git(&["rm", "-q", "tests/answer.rs"]);
    let last = commit(&repo, "[CHORE](cli): тест убран");

    let run = land(&repo, &last);
    assert!(
        run.stdout.contains("red-before-none-found"),
        "{}",
        run.output()
    );
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(!journal_at_head(&repo).contains("w-050"), "приземлено");
}

/// Правка и тест вместе в первом коммите, второй добавил ещё один зелёный тест:
/// доказательство находится по тесту первого коммита, а зелёный второго не мешает
/// (красный прогон — на родителе самого старого коммита работы).
#[test]
fn a_green_test_of_a_later_commit_does_not_hide_the_proof_of_the_first() {
    let repo = defect("range-red-later-green");
    repo.write("src/lib.rs", &answer(1));
    repo.write("tests/answer.rs", RED);
    commit(&repo, "[FIX](cli): правка и тест");
    repo.write("tests/extra.rs", GREEN);
    let last = commit(&repo, "[TEST](cli): ещё один тест");

    let run = land(&repo, &last);
    work_support::assert_ok(&run);
    assert!(
        run.stdout
            .contains("red-before: detected answer::answer_is_one"),
        "{}",
        run.output()
    );
    assert!(
        journal_at_head(&repo).contains("red_before = \"answer::answer_is_one\""),
        "{}",
        journal_at_head(&repo)
    );
}

/// Правка в одном коммите, тест после неё в другом: красный прогон на родителе
/// самого старого коммита, с тестовым файлом в состоянии приземления, находит тест.
#[test]
fn a_test_added_after_the_fix_is_found_on_the_parent_of_the_oldest_commit() {
    let repo = defect("range-red-after-fix");
    repo.write("src/lib.rs", &answer(1));
    commit(&repo, "[FIX](cli): правка");
    repo.write("tests/answer.rs", RED);
    let last = commit(&repo, "[TEST](cli): тест после правки");

    let run = land(&repo, &last);
    work_support::assert_ok(&run);
    assert!(
        run.stdout
            .contains("red-before: detected answer::answer_is_one"),
        "{}",
        run.output()
    );
}

/// Названный `--red-before` в диапазоне работы берёт тот же красный прогон: тест
/// первого коммита падает на родителе самого старого коммита и проходит на дереве
/// приземления; тест, зелёный и без правки, — `red-before-green`.
#[test]
fn a_named_red_before_in_a_range_is_judged_on_the_oldest_parent() {
    let repo = defect("range-red-named");
    repo.write("src/lib.rs", &answer(1));
    repo.write("tests/answer.rs", RED);
    commit(&repo, "[FIX](cli): правка и тест");
    repo.write("tests/extra.rs", GREEN);
    let last = commit(&repo, "[TEST](cli): ещё один тест");
    add_review_naming(&repo, "v-001", "w-050", "a-sonnet", &[RESOLVED], &last);
    let named = |test: &str| {
        repo.tool_env(
            &[
                "work",
                "done",
                "w-050",
                "-m",
                "[FIX](cli): починка",
                "--red-before",
                test,
            ],
            &[("DACC_EXECUTOR", "a-anna")],
        )
    };

    let green = named("answer_is_a_number");
    assert!(
        green.stdout.contains("red-before-green"),
        "{}",
        green.output()
    );
    assert!(!journal_at_head(&repo).contains("w-050"), "приземлено");
    work_support::assert_ok(&named("answer_is_one"));
    assert!(
        journal_at_head(&repo).contains("red_before = \"answer_is_one\""),
        "{}",
        journal_at_head(&repo)
    );
}

/// Тест, который зелёный и без правки, доказательством не служит.
#[test]
fn a_test_that_is_green_without_the_fix_is_refused() {
    let repo = defect("range-red-always-green");
    repo.write("src/lib.rs", &answer(1));
    commit(&repo, "[FIX](cli): правка");
    repo.write("tests/extra.rs", GREEN);
    let last = commit(&repo, "[TEST](cli): тест, зелёный и без правки");

    let run = land(&repo, &last);
    assert!(
        run.stdout.contains("red-before-none-found"),
        "{}",
        run.output()
    );
    assert!(!journal_at_head(&repo).contains("w-050"), "приземлено");
}

/// Работа без содержимого — коммиты работы не меняют ничего, кроме журнала и записи
/// самой работы, — `work done` без путей не приземляет.
#[test]
fn a_work_without_content_is_not_landed_by_done_without_paths() {
    let repo = done_repo("range-no-content");
    let (before, journal) = (head(&repo), journal_at_head(&repo));
    let run = done_as(&repo, "a-plain", "w-002");
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict().ends_with("[no-paths-listed]"),
        "{}",
        run.output()
    );
    assert_refused_untouched_code(&repo, &before, &journal);

    // Запись регистрации с трейлером работы содержимым не считается.
    repo.write("doc/work-new.tsv", "2026-11-07T00:00:00Z\tw-002\t1\n");
    repo.commit_work("[PLAN](work): регистрация", "w-002");
    let (before, journal) = (head(&repo), journal_at_head(&repo));
    let run = done_as(&repo, "a-plain", "w-002");
    assert_eq!(run.code, 2, "{}", run.output());
    assert_refused_untouched_code(&repo, &before, &journal);
}

fn assert_refused_untouched_code(repo: &TempRepo, before: &str, journal: &str) {
    assert_eq!(head(repo), before, "HEAD сдвинут отказом");
    assert_eq!(
        journal_at_head(repo),
        journal,
        "журнал в HEAD изменён отказом"
    );
}

/// `work done w-004` без путей под профилем по умолчанию: дефект w-004 радиуса Local
/// проверки не требует, остаётся доказательство RedBefore.
fn done_w004(repo: &TempRepo) -> Run {
    repo.tool(&["work", "done", "w-004", "-m", "[FIX](cli): починка"])
}

fn commit_as(repo: &TempRepo, subject: &str, work: &str) {
    repo.git(&["add", "-A"]);
    let trailer = format!("Dacc-Work: {work}");
    repo.git(&["commit", "-q", "-m", subject, "-m", &trailer]);
}

/// Один коммит содержимого и журнальное приземление: доказательство снято не с
/// приземляемого коммита, и его зелёная половина — тот же прогон на дереве приземления,
/// что и в диапазоне. Тест, красный в коммите работы и убранный коммитом другой работы,
/// на дереве приземления не исполняется: отказ (до правки приземлялось).
#[test]
fn a_red_test_removed_by_another_works_commit_is_not_green_on_the_landed_tree() {
    let repo = done_repo("range-single-removed");
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn probe_was_red() {\n    assert!(probe::fixed());\n}\n",
    );
    commit_as(&repo, "[TEST](cli): красный тест", "w-004");
    repo.git(&["rm", "-q", "tests/probe.rs"]);
    commit_as(&repo, "[TEST](cli): тест снят", "w-001");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_w004(&repo);
    assert!(
        run.stdout.contains("red-before-not-run") && run.stdout.contains("landed tree"),
        "{}",
        run.output()
    );
    assert_refused_untouched_code(&repo, &before, &journal);
}

/// Тест, который не проходит нигде, красен на родителе и не зелёный на дереве
/// приземления: отказ, а не приземление с найденным доказательством.
#[test]
fn a_test_that_fails_everywhere_is_not_green_on_the_landed_tree() {
    let repo = done_repo("range-single-failing");
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn probe_was_red() {\n    assert_eq!(1 + 1, 3);\n}\n",
    );
    commit_as(&repo, "[TEST](cli): тест, который не проходит", "w-004");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_w004(&repo);
    assert!(
        run.stdout.contains("red-before-not-run") && run.stdout.contains("landed tree"),
        "{}",
        run.output()
    );
    assert_refused_untouched_code(&repo, &before, &journal);
}

/// Контроль: правка и тест в одном коммите содержимого, журнальное приземление
/// приземляется, и красный тест найден на родителе, зелёный — на дереве приземления.
#[test]
fn a_fix_and_its_test_in_one_commit_land_by_done_without_paths() {
    let repo = done_repo("range-single-lands");
    fix(&repo);
    commit_as(&repo, "[FIX](cli): правка и тест", "w-004");

    let run = done_w004(&repo);
    work_support::assert_ok(&run);
    assert!(
        run.stdout
            .contains("red-before: detected probe::probe_was_red"),
        "{}",
        run.output()
    );
}

/// Красный тест `probe::probe_was_red` убран коммитом другой работы, а в другом тестовом
/// бинаре появилась одноимённая функция: зелёная половина сверяет тест по паре
/// `<bin>::<fn>`, а не по имени функции, и приземление отказано (до правки приземлялось
/// с `red_before = probe::probe_was_red`, хотя такого теста в дереве нет).
#[test]
fn a_same_named_test_of_another_binary_is_not_the_proof_test() {
    let repo = done_repo("range-single-other-bin");
    repo.write(
        "tests/probe.rs",
        "#[test]\nfn probe_was_red() {\n    assert!(probe::fixed());\n}\n",
    );
    commit_as(&repo, "[TEST](cli): красный тест", "w-004");
    repo.git(&["rm", "-q", "tests/probe.rs"]);
    repo.write("tests/other.rs", "#[test]\nfn probe_was_red() {}\n");
    commit_as(&repo, "[TEST](cli): другой бинарь", "w-001");
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_w004(&repo);
    assert!(
        run.stdout.contains("red-before-not-run") && run.stdout.contains("probe::probe_was_red"),
        "{}",
        run.output()
    );
    assert_refused_untouched_code(&repo, &before, &journal);
}

/// `work done` — свежее приземление: ручка 1.2 (правка файла правил качества) в коммите содержимого
/// требует право loosen и при закреплении dacc-work ниже 1.2.0; закрепление ручки не снимает.
#[test]
fn a_fresh_done_judges_a_1_2_knob_whatever_the_lock_pins() {
    for pin in ["1.1.0", "1.2.0"] {
        let repo = recheck_repo(&format!("range-fresh-pin-{pin}"), &[]);
        recheck_support::pin(&repo, pin);
        repo.write("clippy.toml", "too-many-lines-threshold = 200\n");
        repo.git(&["add", "-A"]);
        let trailers = "Dacc-Work: w-002\nDacc-Loosen: осознанное решение";
        repo.git(&["commit", "-q", "-m", "[CHORE](cli): линты", "-m", trailers]);
        let (before, journal) = (head(&repo), journal_at_head(&repo));

        let run = done_as(&repo, "a-plain", "w-002");
        assert_refused(&run, "loosen-denied");
        assert!(
            run.stdout.contains("quality file changed: clippy.toml"),
            "pin {pin}: {}",
            run.output()
        );
        assert_refused_untouched(&repo, &run, &before, &journal);
    }
}

/// Предпроверка `work done -- <пути>` судит будущий коммит свежо, как хук commit-msg по индексу:
/// ручка 1.2 без трейлера `Dacc-Loosen` отказывает раньше калитки (код 1, `WORK REFUSED`) и при
/// закреплении dacc-work ниже 1.2.0; закрепление ручки не снимает.
#[test]
fn a_done_with_paths_pre_checks_a_1_2_knob_whatever_the_lock_pins() {
    for pin in ["1.1.0", "1.2.0"] {
        let repo = recheck_repo(&format!("range-precheck-pin-{pin}"), &[]);
        recheck_support::pin(&repo, pin);
        repo.write("clippy.toml", "too-many-lines-threshold = 200\n");
        let run = repo.tool_env(
            &[
                "work",
                "done",
                "w-002",
                "-m",
                "[CHORE](cli): линты",
                "--",
                "clippy.toml",
            ],
            &[("DACC_EXECUTOR", "a-loosener")],
        );
        assert_refused(&run, "loosening-unstated");
        assert!(
            run.stdout.contains("quality file changed: clippy.toml"),
            "pin {pin}: {}",
            run.output()
        );
    }
}
