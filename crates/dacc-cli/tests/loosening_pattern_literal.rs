//! Атом шаблона как ручка ослабления (решение 70, работа w-pattern-string-literal): префикс вместо
//! точного значения и форма без учёта регистра вместо учитывающей ловят не меньше и трейлера не
//! требуют; обратные замены, чужое значение и добавленный вариант, что забирает вхождение через
//! атом, — ручка `pattern changed`, и она называет пару. Оба пути держат правило: команда commit
//! (хук commit-msg по индексу) и `msg-check --range` по истории. В проекции запятая шаблона — `\,`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

/// Проекция правил с одним правилом `ForbiddenPattern`; `pattern` — текст значения в проекции.
fn rules(pattern: &str) -> String {
    format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern={pattern},scope=src/**,production_only=true\n"
    )
}

#[test]
fn a_prefix_instead_of_the_exact_value_needs_no_trailer_and_the_reverse_does() {
    tightens(
        "lit-prefix",
        &rules("\"ANGARABASE_X\""),
        &Change::Rules(&rules("\"ANGARABASE_\"*")),
    );
    loosens(
        "lit-exact",
        &rules("\"ANGARABASE_\"*"),
        &Change::Rules(&rules("\"ANGARABASE_X\"")),
        "dacc.rules pattern changed",
        &["r-env", "`\"ANGARABASE_\"*` -> `\"ANGARABASE_X\"`"],
    );
}

#[test]
fn a_folded_atom_instead_of_a_case_sensitive_one_needs_no_trailer_and_the_reverse_does() {
    tightens(
        "lit-fold",
        &rules("\"pg_catalog.\"*"),
        &Change::Rules(&rules("i\"PG_Catalog.\"*")),
    );
    loosens(
        "lit-unfold",
        &rules("i\"pg_catalog.\"*"),
        &Change::Rules(&rules("\"pg_catalog.\"*")),
        "dacc.rules pattern changed",
        &["r-env", "`i\"pg_catalog.\"*` -> `\"pg_catalog.\"*`"],
    );
}

#[test]
fn a_different_value_a_longer_prefix_and_an_atom_made_a_word_need_a_trailer() {
    loosens(
        "lit-other-value",
        &rules("\"ANGARABASE_A\""),
        &Change::Rules(&rules("\"ANGARABASE_B\"")),
        "dacc.rules pattern changed",
        &["r-env", "`\"ANGARABASE_A\"` -> `\"ANGARABASE_B\"`"],
    );
    loosens(
        "lit-longer-prefix",
        &rules("\"ANGARA\"*"),
        &Change::Rules(&rules("\"ANGARABASE_\"*")),
        "dacc.rules pattern changed",
        &["r-env", "`\"ANGARA\"*` -> `\"ANGARABASE_\"*`"],
    );
    loosens(
        "lit-atom-to-word",
        &rules("var ( \"A\""),
        &Change::Rules(&rules("var ( A")),
        "dacc.rules pattern changed",
        &["r-env", "`var(\"A\"` -> `var(A`"],
    );
}

/// Запятая шаблона в проекции — `\,`; сообщение показывает шаблон каноническим текстом.
#[test]
fn a_pattern_with_a_comma_is_loosened_and_named_in_the_canonical_text() {
    loosens(
        "lit-comma",
        &rules("( \"ANGARABASE_\"* | \\, \"ANGARABASE_\"*"),
        &Change::Rules(&rules("( \"ANGARABASE_\"*")),
        "dacc.rules pattern changed",
        &[
            "r-env",
            "not caught by the new pattern: `,\"ANGARABASE_\"*`",
        ],
    );
    tightens(
        "lit-comma-added",
        &rules("( \"ANGARABASE_\"*"),
        &Change::Rules(&rules("( \"ANGARABASE_\"* | \\, \"ANGARABASE_\"*")),
    );
}

/// Добавленный вариант с атомом, что ловит тот же литерал и содержит прежний вариант, забирает у
/// него вхождение; сообщение называет пару. Вариант, чьи атомы ничего общего с прежним не ловят,
/// свободен.
#[test]
fn an_added_alternative_that_can_meet_an_old_atom_takes_its_position_and_needs_a_trailer() {
    loosens(
        "lit-takeover",
        &rules("\"ab\""),
        &Change::Rules(&rules("\"ab\" | y \"a\"* x")),
        "dacc.rules pattern changed",
        &[
            "r-env",
            "alternative `y \"a\"* x` can take the position of `\"ab\"`",
        ],
    );
    tightens(
        "lit-no-takeover",
        &rules("\"ab\""),
        &Change::Rules(&rules("\"ab\" | y \"c\"* x")),
    );
}
