//! Подъём пола атак не обесценивает проверку (работа w-floor-review-binding,
//! заявка i-floor-review-gap): `work done` поднимает точный `doctest_floor` в
//! `dacc.toml`, когда это единственный отказ калитки, и дерево приземления
//! отличается от проверенного коммита именно этой правкой. Привязка проверки к
//! дереву (ADR-2026-066) прощает ровно её: настройка до и после разбирается, и
//! различие только в `doctest_floor`, причём в большую сторону. Любая иная
//! правка `dacc.toml`, пониженный пол и нечитаемый файл остаются расхождением,
//! названным по пути `dacc.toml`.

use crate::common;
use crate::done_support;
use crate::independence_support;
use crate::work_support;

use common::{Run, TempRepo};
use done_support::{assert_refused_untouched, head, journal_at_head, LIB_AFTER, VALUE_TEST};
use independence_support::*;

/// Атака на элементе: тип не приводится. Калитка считает прошедшей атакой только
/// doctest на элементе: у крейтового doctest нет имени элемента.
const ATTACK: &str = "\n/// Атака: тип не приводится.\n///\n/// ```compile_fail,E0308\n/// let _: u8 = \"x\";\n/// ```\npub struct Attack;\n";

fn floor(value: usize) -> String {
    format!("doctest_floor = \"{value}\"\n")
}

/// Крейт с кодом `lib`, точным полом `floor` в корневом коммите и работой
/// w-010 радиуса Crate, начатой a-opus.
fn started(name: &str, floor_value: usize, lib: &str) -> TempRepo {
    let repo = indep_repo(name, &[("w-010", Some("Crate"))]);
    repo.write("dacc.toml", &floor(floor_value));
    repo.write("src/lib.rs", lib);
    done_support::fold_into_root(&repo);
    start(&repo, "w-010", "a-opus");
    repo
}

/// Содержание работы с одной новой атакой: при полу 0 калитка просит поднять его.
fn with_attack(repo: &TempRepo) {
    repo.write("src/lib.rs", &format!("{LIB_AFTER}{ATTACK}"));
    repo.write("tests/value.rs", VALUE_TEST);
}

/// `work done` работы w-010 от профиля `landing`; `extra` — флаги перед путями.
fn done_as(repo: &TempRepo, landing: &str, extra: &[&str], paths: &[&str]) -> Run {
    let mut args = vec!["work", "done", "w-010", "-m", "[FEAT](cli): значение"];
    args.extend_from_slice(extra);
    args.push("--");
    args.extend_from_slice(paths);
    repo.tool_env(&args, &[("DACC_EXECUTOR", landing)])
}

/// Отказ `review-stale`, названный по пути `dacc.toml`, и никаких следов.
fn assert_stale_over_config(repo: &TempRepo, run: &Run, before: &str, journal: &str) {
    assert_refused_untouched(repo, run, before, journal);
    assert!(run.stdout.contains("review-stale"), "{}", run.output());
    let out = run.output();
    assert!(out.contains("v-001"), "{out}");
    assert!(out.contains("dacc.toml"), "{out}");
}

/// (a) Проверка привязана к снимку с новыми атаками; `work done` поднимает пол
/// при приземлении, и дерево отличается от проверенного только этим подъёмом:
/// приземление проходит, без `review-stale`.
#[test]
fn a_raised_floor_does_not_make_the_review_stale() {
    let repo = started(
        "floor-bind-raise",
        0,
        "//! Probe crate for the full gate.\n",
    );
    with_attack(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);

    // Содержание закоммичено снимком проверки: коммит приземления — без путей,
    // и подъём пола (`dacc.toml`) — единственное, что он несёт кроме журнала.
    let run = done_as(&repo, "a-anna", &[], &[]);
    work_support::assert_ok(&run);
    assert!(
        run.stdout.contains("regenerated: dacc.toml"),
        "{}",
        run.output()
    );
    let config = repo.git(&["show", "HEAD:dacc.toml"]);
    assert!(config.contains("doctest_floor = \"1\""), "{config}");
    let files = repo.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert!(files.lines().any(|line| line == "dacc.toml"), "{files}");
    let journal = journal_at_head(&repo);
    assert!(
        journal.contains("event = \"landed\"\nwork = \"w-010\""),
        "{journal}"
    );
}

/// (b) Приземление, кроме пола, правит и иной ключ `dacc.toml` уже после
/// проверки: расхождение, проверка устарела и называет `dacc.toml`. Проверка
/// привязки идёт раньше калитки в каждой попытке `work done`, поэтому случаев
/// два: пол правка не трогает (до подъёма его калитка не дошла, расхождение —
/// иной ключ уже в первой попытке) и пол поднят той же правкой (подъём плюс иной
/// ключ: подъём второй ключ не прощает).
#[test]
fn a_raised_floor_beside_another_key_stays_a_divergence() {
    for (name, written_floor) in [("floor-bind-other-held", 0), ("floor-bind-other-raised", 1)] {
        let repo = started(name, 0, "//! Probe crate for the full gate.\n");
        with_attack(&repo);
        add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
        repo.write(
            "dacc.toml",
            &format!("{}commit_rules = \"project rules\"\n", floor(written_floor)),
        );
        let (before, journal) = (head(&repo), journal_at_head(&repo));

        let run = done_as(
            &repo,
            "a-anna",
            &[],
            &["src/lib.rs", "tests/value.rs", "dacc.toml"],
        );
        assert_stale_over_config(&repo, &run, &before, &journal);
    }
}

/// (c) Пониженный пол — ослабление, а не ужесточение: даже у профиля с правом
/// loosen и с трейлером привязка проверки его не прощает. Основа: пол 1 и одна
/// атака; работа убирает атаку и опускает пол до 0, и калитка этот пол принимает.
#[test]
fn a_lowered_floor_is_a_divergence_even_for_a_holder_of_loosen() {
    let repo = started(
        "floor-bind-lowered",
        1,
        &format!("//! Probe crate for the full gate.\n{ATTACK}"),
    );
    repo.write("src/lib.rs", LIB_AFTER);
    repo.write("tests/value.rs", VALUE_TEST);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("dacc.toml", &floor(0));
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_as(
        &repo,
        "a-loosener",
        &["--trailer", "Dacc-Loosen: осознанное решение"],
        &["src/lib.rs", "tests/value.rs", "dacc.toml"],
    );
    assert_stale_over_config(&repo, &run, &before, &journal);
}

/// Сравнение — по значениям, не по строкам. Правка без подъёма (здесь —
/// комментарий) подъёмом пола не считается и остаётся расхождением...
#[test]
fn a_comment_edit_without_a_raise_stays_a_divergence() {
    let repo = started(
        "floor-bind-comment",
        0,
        "//! Probe crate for the full gate.\n",
    );
    done_support::feature(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("dacc.toml", &format!("# пояснение\n{}", floor(0)));
    let (before, journal) = (head(&repo), journal_at_head(&repo));

    let run = done_as(
        &repo,
        "a-anna",
        &[],
        &["src/lib.rs", "tests/value.rs", "dacc.toml"],
    );
    assert_stale_over_config(&repo, &run, &before, &journal);
}

/// ...а комментарий рядом с подъёмом (пол поднят той же правкой) смысла не
/// несёт: все значения настройки, кроме пола, равны проверенным.
#[test]
fn a_comment_beside_the_raise_changes_no_value() {
    let repo = started(
        "floor-bind-comment-raise",
        0,
        "//! Probe crate for the full gate.\n",
    );
    with_attack(&repo);
    add_review(&repo, "v-001", "w-010", "a-sonnet", &[RESOLVED]);
    repo.write("dacc.toml", &format!("# пояснение\n{}", floor(1)));

    let run = done_as(
        &repo,
        "a-anna",
        &[],
        &["src/lib.rs", "tests/value.rs", "dacc.toml"],
    );
    work_support::assert_ok(&run);
    let config = repo.git(&["show", "HEAD:dacc.toml"]);
    assert!(config.contains("# пояснение"), "{config}");
    assert!(config.contains("doctest_floor = \"1\""), "{config}");
}
