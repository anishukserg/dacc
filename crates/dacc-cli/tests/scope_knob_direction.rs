//! Направление ручки области (ADR-2026-061 и 068, работа-дефект w-scope-knob-direction).
//!
//! Область правила — где оно действует, поэтому ослабляет правило сужение: снятый включающий
//! шаблон и добавленное исключение (ручка `scope narrowed`); область, у которой шаблоны
//! переписаны или расширены и сужены сразу, сравнению не поддаётся и ослабляет консервативно
//! (ручка `scope changed`). Расширение — добавленный включающий шаблон и снятое исключение —
//! ужесточает и трейлера `Dacc-Loosen` не требует. Так для каждой меры с областью:
//! `ForbiddenPattern`, `MarkerNear`, `PatternInventory`. Оба пути держат правило: команда commit
//! (хук commit-msg по индексу) и `msg-check --range` по истории.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{base, commit, loosens, tightens, Change, HEADER};

/// Проекция правил с одним правилом меры; идентификатор тот же `r-env`, что в основе: на него
/// ссылается список долга, который строит `base`.
type Rules = fn(&str) -> String;

fn forbidden(scope: &str) -> String {
    format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern=std::env::var,scope={scope},production_only=true\n"
    )
}

fn marker(scope: &str) -> String {
    format!(
        "{HEADER}r-env\tmarker-near\tpattern=unsafe {{,marker=SAFETY:,window=2,scope={scope},production_only=true\n"
    )
}

fn inventory(scope: &str) -> String {
    format!(
        "{HEADER}r-env\tpattern-inventory\tpattern=unsafe {{,scope={scope},production_only=true,mode=exact\n"
    )
}

const MEASURES: [(&str, Rules); 3] = [
    ("forbidden", forbidden),
    ("marker", marker),
    ("inventory", inventory),
];

const SCOPE: &str = "src/query/**;src/engine/**;!src/query/gen/**;!src/engine/gen/**";

#[test]
fn a_removed_include_glob_is_a_loosening() {
    let narrower = "src/query/**;!src/query/gen/**;!src/engine/gen/**";
    for (kind, rules) in MEASURES {
        loosens(
            &format!("{kind}-include-removed"),
            &rules(SCOPE),
            &Change::Rules(&rules(narrower)),
            "dacc.rules scope narrowed",
            &["r-env", "removed `src/engine/**`"],
        );
    }
}

#[test]
fn an_added_exclusion_is_a_loosening() {
    let narrower = format!("{SCOPE};!src/query/old/**");
    for (kind, rules) in MEASURES {
        loosens(
            &format!("{kind}-exclusion-added"),
            &rules(SCOPE),
            &Change::Rules(&rules(&narrower)),
            "dacc.rules scope narrowed",
            &["r-env", "added the exclusion `src/query/old/**`"],
        );
    }
}

/// Переписанный шаблон — не вложение ни в ту, ни в другую сторону: язык шаблонов не сравнивается,
/// и ослабляет консервативно, даже когда новый шаблон на деле шире.
#[test]
fn a_rewritten_include_glob_is_a_loosening_named_scope_changed() {
    let rewritten = "src/query/*;src/engine/**;!src/query/gen/**;!src/engine/gen/**";
    for (kind, rules) in MEASURES {
        loosens(
            &format!("{kind}-include-rewritten"),
            &rules(SCOPE),
            &Change::Rules(&rules(rewritten)),
            "dacc.rules scope changed",
            &["r-env", "removed `src/query/**`", "added `src/query/*`"],
        );
    }
    let wider_by_text = "src/**;!src/query/gen/**;!src/engine/gen/**";
    for (kind, rules) in MEASURES {
        loosens(
            &format!("{kind}-include-replaced"),
            &rules(SCOPE),
            &Change::Rules(&rules(wider_by_text)),
            "dacc.rules scope changed",
            &["r-env", "added `src/**`"],
        );
    }
}

/// Расширение с одной стороны и сужение с другой в одном коммите — тоже несравнимо.
#[test]
fn a_widening_together_with_a_narrowing_is_a_loosening_named_scope_changed() {
    let mixed = format!("{SCOPE};src/other/**;!src/query/old/**");
    for (kind, rules) in MEASURES {
        loosens(
            &format!("{kind}-widen-and-narrow"),
            &rules(SCOPE),
            &Change::Rules(&rules(&mixed)),
            "dacc.rules scope changed",
            &[
                "r-env",
                "added `src/other/**`",
                "added the exclusion `src/query/old/**`",
            ],
        );
    }
}

#[test]
fn an_added_include_glob_is_a_tightening() {
    let wider = format!("{SCOPE};src/other/**");
    for (kind, rules) in MEASURES {
        tightens(
            &format!("{kind}-include-added"),
            &rules(SCOPE),
            &Change::Rules(&rules(&wider)),
        );
    }
}

#[test]
fn a_removed_exclusion_is_a_tightening() {
    let wider = "src/query/**;src/engine/**;!src/query/gen/**";
    for (kind, rules) in MEASURES {
        tightens(
            &format!("{kind}-exclusion-removed"),
            &rules(SCOPE),
            &Change::Rules(&rules(wider)),
        );
    }
}

/// Добавленный включающий шаблон и снятое исключение вместе — по-прежнему только расширение.
#[test]
fn an_added_include_with_a_removed_exclusion_is_a_tightening() {
    let wider = "src/query/**;src/engine/**;src/other/**;!src/query/gen/**";
    for (kind, rules) in MEASURES {
        tightens(
            &format!("{kind}-widen-both"),
            &rules(SCOPE),
            &Change::Rules(&rules(wider)),
        );
    }
}

/// Порядок и повторы элементов области смысла не меняют: тот же набор не ослабляет.
#[test]
fn the_order_of_the_scope_does_not_matter() {
    let shuffled = "!src/engine/gen/**;src/engine/**;!src/query/gen/**;src/query/**";
    for (kind, rules) in MEASURES {
        tightens(
            &format!("{kind}-scope-shuffled"),
            &rules(SCOPE),
            &Change::Rules(&rules(shuffled)),
        );
    }
}

/// Правило сужено, а второе правило для вырезанной части заведено с нестрогими параметрами:
/// сужение первого называется ослаблением, и без трейлера этот путь закрыт.
#[test]
fn narrowing_a_rule_to_hand_a_part_of_the_code_to_another_rule_needs_the_trailer() {
    let from = forbidden(SCOPE);
    let both = format!(
        "{HEADER}r-env\tforbidden-pattern\tpattern=std::env::var,scope=src/query/**;!src/query/gen/**;!src/engine/gen/**,production_only=true\n\
         r-env-engine\tforbidden-pattern\tpattern=std::env::vars,scope=src/engine/**,production_only=true\n"
    );
    loosens(
        "narrowed-and-split",
        &from,
        &Change::Rules(&both),
        "dacc.rules scope narrowed",
        &["r-env", "removed `src/engine/**`"],
    );
}

/// Все сужения одного коммита называются вместе: снятый включающий шаблон и добавленное
/// исключение — по ручке на каждое.
#[test]
fn every_narrowing_of_one_commit_is_named() {
    let narrower = "src/query/**;!src/query/gen/**;!src/engine/gen/**;!src/query/old/**";
    for (kind, rules) in MEASURES {
        let repo = base(&format!("{kind}-narrow-many"), &rules(SCOPE));
        repo.write("dacc.rules", &rules(narrower));
        let run = commit(&repo, None, &["dacc.rules"]);
        assert_eq!(run.code, 4, "{kind}: {}", run.output());
        let out = run.output();
        for named in [
            "dacc.rules scope narrowed",
            "removed `src/engine/**`",
            "added the exclusion `src/query/old/**`",
        ] {
            assert!(out.contains(named), "{kind}: нет «{named}»: {out}");
        }
        assert!(
            !out.contains("scope widened") && !out.contains("scope changed"),
            "{kind}: {out}"
        );
    }
}
