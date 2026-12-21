//! Запись upgrade! говорит, нужно ли действие (решение 76, работа
//! w-upgrade-action): `cargo dacc upgrade` показывает сначала обязательные записи
//! с текстом how, затем остальные по строке, и ответ укладывается в потолок
//! читающих команд; `ls upgrade` называет действие статусом. Настоящая команда
//! на временном репозитории, а не вызов функций. Записи в этих репозиториях — собственные
//! записи проекта, поэтому `upgrade` читает их с флагом `--registry`: без него команда
//! отвечает записями DACC, поставляемыми с инструментом (`upgrade_shipped`).

use crate::common;

use common::upgrade::{at, crowd, mixed, repo_with, stdout, LIMIT};

/// Первая строка называет число обязательных и остальных; запись старой формы
/// считается обязательной.
#[test]
fn the_first_line_counts_required_and_other() {
    let repo = mixed("upgrade-action-count");
    let out = stdout(&repo, &["upgrade", "--registry", "0.0.1", "0.8.0"]);
    assert_eq!(
        out.lines().next(),
        Some("upgrade 0.0.1 -> 0.8.0: 2 required, 2 other"),
        "{out}"
    );
}

/// Обязательные идут первыми и с текстом how; запись старой формы названа
/// `Unmarked`, но показана как обязательная; остальные — по строке без how.
#[test]
fn required_come_first_with_how_and_the_rest_in_one_line() {
    let repo = mixed("upgrade-action-order");
    let out = stdout(&repo, &["upgrade", "--registry", "0.0.1", "0.8.0"]);
    for shown in ["HOW-OLD do this", "HOW-MUST do that"] {
        assert!(out.contains(shown), "{shown}: {out}");
    }
    for hidden in ["HOW-QUIET", "HOW-CALM"] {
        assert!(!out.contains(hidden), "{hidden}: {out}");
    }
    let last_required = at(&out, "HOW-MUST").max(at(&out, "HOW-OLD"));
    for quiet in ["u-0-7-0-quiet", "u-0-8-0-calm"] {
        assert!(
            at(&out, quiet) > last_required,
            "{quiet} раньше обязательных: {out}"
        );
    }
    assert!(at(&out, "u-0-7-0-old") < at(&out, "u-0-8-0-must"), "{out}");
    let old = out.lines().find(|line| line.contains("u-0-7-0-old"));
    assert!(old.is_some_and(|line| line.contains("Unmarked")), "{out}");
    let must = out.lines().find(|line| line.contains("u-0-8-0-must"));
    assert!(must.is_some_and(|line| line.contains("Required")), "{out}");
    // Остальные: идентификатор и начало subject в одной строке.
    let quiet = out.lines().find(|line| line.contains("u-0-7-0-quiet"));
    assert!(
        quiet.is_some_and(|line| line.contains("quiet subject")),
        "{out}"
    );
    assert_eq!(out.matches("u-0-8-0-calm").count(), 1, "{out}");
}

/// Диапазон прежний: записи в (from, to]; без `from` — точное совпадение с `to`.
#[test]
fn the_range_is_the_one_of_before() {
    let repo = mixed("upgrade-action-range");
    let out = stdout(&repo, &["upgrade", "--registry", "0.7.0", "0.8.0"]);
    assert!(
        out.starts_with("upgrade 0.7.0 -> 0.8.0: 1 required, 1 other\n"),
        "{out}"
    );
    assert!(!out.contains("u-0-7-0"), "{out}");
    let exact = stdout(&repo, &["upgrade", "--registry", "0.7.0"]);
    assert!(exact.contains("u-0-7-0-old"), "{exact}");
    assert!(!exact.contains("u-0-8-0"), "{exact}");
    let empty = stdout(&repo, &["upgrade", "--registry", "0.8.0", "0.9.0"]);
    assert_eq!(
        empty,
        "no upgrade steps in doc/upgrade for 0.8.0 -> 0.9.0\n"
    );
}

/// `ls upgrade` называет статусом действие, а заголовком — начало subject;
/// `--status required` отбирает без учёта регистра, как у остальных видов.
#[test]
fn ls_names_the_action_as_status_and_the_subject_as_title() {
    let repo = mixed("upgrade-action-ls");
    let out = stdout(&repo, &["ls", "upgrade"]);
    for line in [
        "u-0-7-0-old  Unmarked  old form subject\n",
        "u-0-7-0-quiet  None  quiet subject\n",
        "u-0-8-0-calm  None  calm subject\n",
        "u-0-8-0-must  Required  must subject\n",
    ] {
        assert!(out.contains(line), "{line:?} нет в:\n{out}");
    }
    let required = stdout(&repo, &["ls", "upgrade", "--status", "required"]);
    assert_eq!(required, "u-0-8-0-must  Required  must subject\n");
    let none = stdout(&repo, &["ls", "upgrade", "--status", "NONE"]);
    assert_eq!(none.lines().count(), 2, "{none}");
    let unmarked = stdout(&repo, &["ls", "upgrade", "--status", "unmarked"]);
    assert_eq!(unmarked, "u-0-7-0-old  Unmarked  old form subject\n");
}

/// Длинный subject в перечне обрезан по границе символа: перечень записей с
/// subject в килобайты не выбивается из своего потолка.
#[test]
fn ls_clips_a_long_subject() {
    let long = "ж".repeat(2000);
    let repo = repo_with(
        "upgrade-action-ls-clip",
        &[("u-0-9-0-long", "0.9.0", Some("None"), &long, "h")],
    );
    let out = stdout(&repo, &["ls", "upgrade"]);
    assert!(out.starts_with("u-0-9-0-long  None  жжж"), "{out}");
    assert!(out.trim_end().ends_with('…'), "{out}");
    assert!(out.len() < 400, "{}", out.len());
}

/// Потолок: первым режется хвост строк без действия, обязательные остаются
/// целиком; обрезка названа строкой `shown X of Y` с тем, как получить остальное.
#[test]
fn the_cut_takes_the_quiet_tail_first() {
    let repo = crowd("upgrade-action-cut", 4, 1000, 120);
    let out = stdout(&repo, &["upgrade", "--registry", "0.0.1", "0.6.0"]);
    assert!(out.len() <= LIMIT, "{}", out.len());
    for index in 0..4 {
        assert!(out.contains(&format!("REQ{index:03}-")), "{index}: {out}");
    }
    assert!(out.contains("u-0-6-0-quiet-000"), "{out}");
    assert!(!out.contains("u-0-6-0-quiet-119"), "{out}");
    let last = out.lines().last().unwrap_or("");
    assert!(last.starts_with("shown "), "{last}");
    assert!(last.contains(" of 124 steps"), "{last}");
    assert!(
        last.ends_with("cargo dacc upgrade --registry 0.0.1 0.6.0 --full"),
        "{last}"
    );
    assert!(
        out.starts_with("upgrade 0.0.1 -> 0.6.0: 4 required, 120 other\n"),
        "{out}"
    );
}

/// `--full` снимает потолок: ни одна запись не потеряна, и how каждой
/// обязательной на месте.
#[test]
fn full_lifts_the_ceiling_and_loses_nothing() {
    let repo = crowd("upgrade-action-full", 4, 1000, 120);
    let out = stdout(
        &repo,
        &["upgrade", "--registry", "0.0.1", "0.6.0", "--full"],
    );
    assert!(out.len() > LIMIT, "{}", out.len());
    for index in 0..4 {
        assert!(out.contains(&format!("REQ{index:03}-")), "{index}");
    }
    for index in 0..120 {
        assert!(
            out.contains(&format!("u-0-6-0-quiet-{index:03}")),
            "{index}"
        );
    }
    assert!(!out.contains("shown "), "{out}");
}

/// Обязательные не помещаются с how: все названы по строке, how нет ни у одной,
/// за списком стоит строка, как прочесть how, а остальные идут после списка.
#[test]
fn required_that_do_not_fit_with_how_are_named_one_line_each() {
    let repo = crowd("upgrade-action-compact", 12, 1500, 3);
    let out = stdout(&repo, &["upgrade", "--registry", "0.0.1", "0.6.0"]);
    assert!(out.len() <= LIMIT, "{}", out.len());
    assert_eq!(
        out.lines().next(),
        Some("upgrade 0.0.1 -> 0.6.0: 12 required, 3 other"),
        "{out}"
    );
    for index in 0..12 {
        let line = format!("u-0-5-0-req-{index:03} [Required, 0.5.0] обязательная {index}\n");
        assert_eq!(out.matches(&line).count(), 1, "{line}: {out}");
    }
    assert!(!out.contains("REQ"), "how не показан: {out}");
    let hint = "the how of a step: cargo dacc show <id>; all of them: cargo dacc upgrade --registry 0.0.1 0.6.0 --full\n";
    assert_eq!(out.matches(hint).count(), 1, "{out}");
    assert!(at(&out, "u-0-5-0-req-011") < at(&out, hint), "{out}");
    assert!(at(&out, hint) < at(&out, "u-0-6-0-quiet-000"), "{out}");
    // Остальные влезли, поэтому ничего не усечено.
    for index in 0..3 {
        assert!(out.contains(&format!("u-0-6-0-quiet-{index:03}")), "{out}");
    }
    assert!(!out.contains("shown "), "{out}");
    let full = stdout(
        &repo,
        &["upgrade", "--registry", "0.0.1", "0.6.0", "--full"],
    );
    assert!(full.contains("REQ011-"), "{full}");
    assert!(!full.contains("the how of a step"), "{full}");
}

/// How показан у всех обязательных или ни у одной: никакого частичного показа.
#[test]
fn how_is_shown_for_all_the_required_or_for_none() {
    let fits = stdout(
        &crowd("upgrade-action-all", 6, 1000, 2),
        &["upgrade", "--registry", "0.0.1", "0.6.0"],
    );
    assert_eq!(fits.matches("REQ").count(), 6, "{fits}");
    let over = stdout(
        &crowd("upgrade-action-none", 9, 1000, 2),
        &["upgrade", "--registry", "0.0.1", "0.6.0"],
    );
    assert_eq!(over.matches("REQ").count(), 0, "{over}");
    for index in 0..9 {
        assert!(
            over.contains(&format!("u-0-5-0-req-{index:03} [Required")),
            "{over}"
        );
    }
}

/// Одних строк обязательных больше потолка: режется их хвост, строка усечения
/// называет, сколько обязательных не показано; остальные не показаны вовсе.
#[test]
fn required_lines_over_the_ceiling_are_cut_and_the_cut_says_so() {
    let repo = crowd("upgrade-action-lines-cut", 200, 100, 5);
    let out = stdout(&repo, &["upgrade", "--registry", "0.0.1", "0.6.0"]);
    assert!(out.len() <= LIMIT, "{}", out.len());
    assert!(out.contains("u-0-5-0-req-000 [Required"), "{out}");
    assert!(!out.contains("u-0-5-0-req-199"), "{out}");
    assert!(!out.contains("u-0-6-0-quiet-000"), "{out}");
    assert!(
        out.contains("the how of a step: cargo dacc show <id>"),
        "{out}"
    );
    let last = out.lines().last().unwrap_or("");
    assert!(last.starts_with("shown "), "{last}");
    assert!(last.contains(" of 205 steps"), "{last}");
    assert!(last.contains("required not shown"), "{last}");
    assert!(
        last.ends_with("cargo dacc upgrade --registry 0.0.1 0.6.0 --full"),
        "{last}"
    );
}

/// Обязательные влезают строками, но не все остальные: `shown X of Y` касается
/// только остальных, а обязательные названы целиком.
#[test]
fn the_cut_of_a_compact_answer_touches_only_the_quiet() {
    let repo = crowd("upgrade-action-compact-cut", 12, 1500, 400);
    let out = stdout(&repo, &["upgrade", "--registry", "0.0.1", "0.6.0"]);
    assert!(out.len() <= LIMIT, "{}", out.len());
    for index in 0..12 {
        assert!(
            out.contains(&format!("u-0-5-0-req-{index:03} [Required")),
            "{out}"
        );
    }
    assert!(out.contains("u-0-6-0-quiet-000"), "{out}");
    assert!(!out.contains("u-0-6-0-quiet-399"), "{out}");
    let last = out.lines().last().unwrap_or("");
    assert!(last.contains(" of 412 steps;"), "{last}");
    assert!(!last.contains("required not shown"), "{last}");
}

/// `--full` есть у `upgrade`, но не у `ls`: потолок снимается там, где команда
/// его называет; а лишний или неизвестный аргумент — отказ.
#[test]
fn flags_are_taken_where_the_form_names_them() {
    let repo = mixed("upgrade-action-flags");
    let ls = repo.tool(&["ls", "upgrade", "--full"]);
    assert_eq!(ls.code, 2, "{}", ls.output());
    let wrong = repo.tool(&["upgrade", "--registry", "0.0.1", "0.8.0", "extra"]);
    assert_eq!(wrong.code, 2, "{}", wrong.output());
    let unknown = repo.tool(&["upgrade", "--registry", "0.8.0", "--wide"]);
    assert_eq!(unknown.code, 2, "{}", unknown.output());
}
