//! Альтернативы шаблона как ручка ослабления (решение 70, работа w-pattern-alternation): снятый
//! вариант, который не ловится другим, — ручка `pattern changed`, и она называет вариант; добавленный
//! вариант и перестановка трейлера не требуют. Оба пути держат правило: команда commit (хук
//! commit-msg по индексу) и `msg-check --range` по истории. В проекции знак кода `\|` пишется `\\|`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use common::TempRepo;
use loosening::{commit, loosens, tightens, Change, ALLOW_PATH, HEADER, LOCK, TAXONOMY, WORK};

/// Проекция правил с одним правилом `MarkerNear`, окно 0; `pattern` — текст значения в проекции.
fn marker_rules(pattern: &str) -> String {
    format!("{HEADER}r-env\tmarker-near\tpattern={pattern},marker=SAFETY:,window=0,scope=src/**,production_only=true\n")
}

/// Проекция правил с одним правилом `ForbiddenPattern`; `pattern` — текст значения в проекции.
fn rules(pattern: &str) -> String {
    format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern={pattern},scope=src/**,production_only=true\n"
    )
}

#[test]
fn a_dropped_alternative_is_a_loosening_and_the_message_names_it() {
    let from = rules("std::env::var | std::env::vars");
    let to = rules("std::env::var");
    loosens(
        "alt-dropped",
        &from,
        &Change::Rules(&to),
        "dacc.rules pattern changed",
        &["r-env", "`std::env::vars`", "not caught by the new pattern"],
    );
}

#[test]
fn a_dropped_alternative_with_a_code_pipe_is_named_with_the_backslash() {
    let from = rules("a \\\\|\\\\| b | c");
    let to = rules("c d | a \\\\|\\\\| b");
    loosens(
        "alt-dropped-code-pipe",
        &from,
        &Change::Rules(&to),
        "dacc.rules pattern changed",
        &["r-env", "`c`"],
    );
}

#[test]
fn an_added_alternative_a_permutation_and_a_shortened_alternative_need_no_trailer() {
    let from = rules("std::env::var | Rc");
    tightens(
        "alt-added",
        &from,
        &Change::Rules(&rules("std::env::var | Rc | Arc")),
    );
    tightens(
        "alt-permuted",
        &from,
        &Change::Rules(&rules("Rc | std::env::var")),
    );
    tightens(
        "alt-shortened",
        &from,
        &Change::Rules(&rules("env::var | Rc")),
    );
    // Альтернатива появилась у шаблона, у которого её не было, и прежний вариант остался.
    tightens(
        "alt-from-single",
        &rules("std::env::var"),
        &Change::Rules(&rules("std::env::var | Rc")),
    );
}

/// Забирать позицию может и вариант, что остался (`c c` теряет соседа `a c`), и сужение шаблона из
/// одного варианта (`a a b` -> `a a` на `a a a b`); обычное сужение свободно.
#[test]
fn a_kept_variant_and_a_single_narrowing_that_take_a_position_need_a_trailer() {
    loosens(
        "alt-kept-takes",
        &rules("c c | a c"),
        &Change::Rules(&rules("c | c c")),
        "dacc.rules pattern changed",
        &["r-env", "alternative `c c` can take the position of `a c`"],
    );
    loosens(
        "alt-single-narrowing",
        &rules("a a b"),
        &Change::Rules(&rules("a a")),
        "dacc.rules pattern changed",
        &[
            "r-env",
            "alternative `a a` can take the position of `a a b`",
        ],
    );
    tightens(
        "alt-ordinary-narrowing",
        &rules("std::env::var"),
        &Change::Rules(&rules("env::var")),
    );
}

/// Общее правило храповика: шаблон, который не разобрать, строже не считается, и на старой стороне
/// сравнения тоже. Старая сторона читается из HEAD тем же разбором; если проекция там не читается
/// (здесь `a || b`, положенный в HEAD в обход хука), правка на `a \|\| b` проходит только с трейлером
/// `Dacc-Loosen`, а отказ без него называет строку проекции и причину.
#[test]
fn an_old_projection_that_does_not_parse_is_never_stricter_so_its_rewrite_needs_a_trailer() {
    let repo = TempRepo::new("alt-unparsable-old");
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", "doctest_floor = \"47\"\n");
    repo.write("dacc.rules", &rules("a || b"));
    repo.write(ALLOW_PATH, HEADER);
    repo.git(&["add", "-A"]);
    // HEAD с негодным шаблоном: хук его не видел.
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.write("dacc.rules", &rules("a \\\\|\\\\| b"));

    let refused = commit(&repo, None, &["dacc.rules"]);
    assert_eq!(refused.code, 4, "{}", refused.output());
    let out = refused.output();
    assert!(
        out.contains("dacc.rules: line 2: parameter `pattern`")
            && out.contains("empty alternative"),
        "{out}"
    );
    let accepted = commit(
        &repo,
        Some("Dacc-Loosen: негодный шаблон a || b переписан"),
        &["dacc.rules"],
    );
    assert_eq!(accepted.code, 0, "{}", accepted.output());
}

/// Добавленный вариант, что содержит прежний, забирает у него вхождение и прячет нарушение; без
/// трейлера такой коммит отказывает, а сообщение называет пару. Тот же шаблон без забирающего
/// варианта проходит свободно.
#[test]
fn an_added_alternative_that_takes_the_position_of_an_old_one_needs_a_trailer() {
    let from = marker_rules("unsafe {");
    loosens(
        "alt-takeover-marker",
        &from,
        &Change::Rules(&marker_rules("unsafe { | ; unsafe {")),
        "dacc.rules pattern changed",
        &[
            "r-env",
            "alternative `;unsafe{` can take the position of `unsafe{`",
        ],
    );
    loosens(
        "alt-takeover-forbidden",
        &rules("a b"),
        &Change::Rules(&rules("a b | b c")),
        "dacc.rules pattern changed",
        &["r-env", "alternative `b c` can take the position of `a b`"],
    );
    tightens(
        "alt-no-takeover",
        &from,
        &Change::Rules(&marker_rules("unsafe { | unsafe fn")),
    );
}
