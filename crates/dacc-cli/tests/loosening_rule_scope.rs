//! Охват правила и мера в байтах как ручки ослабления (ADR-2026-061 и 068, работа w-rule-scope):
//! охват — там, где правило действует, и мягче то, что видит меньше. Убранный член, переход от всех
//! членов к списку, убранный включающий шаблон области, добавленное исключение, переход от всех файлов
//! к области и выросший предел в байтах — ручки `dacc.rules`, которые требуют трейлер `Dacc-Loosen`.
//! Обратные шаги (больше членов, пустой список, шире область, ниже предел) ужесточают и трейлера не
//! требуют. Оба пути держат правило: команда commit (хук commit-msg по индексу) и
//! `msg-check --range`.

mod common;

#[path = "support/loosening.rs"]
mod loosening;
use loosening::{loosens, tightens, Change, HEADER};

const SIZE: &str = "r-size\tfile-lines\tlimit=500,test_limit=500";

fn rules(line: &str) -> String {
    format!("{HEADER}{line}\n")
}

/// Правило `file-lines` с охватом `reach` (после параметров меры, через запятую).
fn size(reach: &str) -> String {
    rules(&format!("{SIZE}{reach}"))
}

/// Охват — там, где правило действует: меньше членов мягче. Убранный член и переход от всех членов к
/// списку требуют трейлера; больше членов и пустой список строже и трейлера не требуют.
#[test]
fn fewer_members_is_a_loosening_and_more_or_all_members_is_not() {
    let one = size(",members=alpha");
    let two = size(",members=alpha;beta");
    loosens(
        "members-removed",
        &two,
        &Change::Rules(&one),
        "dacc.rules members narrowed",
        &["r-size", "removed `beta`"],
    );
    loosens(
        "members-from-all",
        &size(""),
        &Change::Rules(&one),
        "dacc.rules members narrowed",
        &["r-size", "every member -> `alpha`"],
    );
    tightens("members-added", &one, &Change::Rules(&two));
    tightens("members-emptied", &one, &Change::Rules(&size("")));
}

#[test]
fn a_narrower_scope_is_a_loosening_and_a_wider_one_is_not() {
    let query = size(",scope=src/query/**;src/io/**;!src/query/gen/**");
    loosens(
        "scope-include-removed",
        &query,
        &Change::Rules(&size(",scope=src/query/**;!src/query/gen/**")),
        "dacc.rules scope narrowed",
        &["r-size", "removed `src/io/**`"],
    );
    loosens(
        "scope-exclusion-added",
        &query,
        &Change::Rules(&size(
            ",scope=src/query/**;src/io/**;!src/query/gen/**;!src/io/old/**",
        )),
        "dacc.rules scope narrowed",
        &["added the exclusion `src/io/old/**`"],
    );
    loosens(
        "scope-from-all",
        &size(""),
        &Change::Rules(&size(",scope=src/query/**")),
        "dacc.rules scope narrowed",
        &["r-size", "every file -> `src/query/**`"],
    );
    loosens(
        "scope-rewritten",
        &query,
        &Change::Rules(&size(
            ",scope=src/query/exec/**;src/io/**;!src/query/gen/**",
        )),
        "dacc.rules scope changed",
        &[
            "r-size",
            "removed `src/query/**`",
            "added `src/query/exec/**`",
        ],
    );
    tightens(
        "scope-glob-added",
        &query,
        &Change::Rules(&size(
            ",scope=src/query/**;src/io/**;src/other/**;!src/query/gen/**",
        )),
    );
    tightens(
        "scope-exclusion-removed",
        &query,
        &Change::Rules(&size(",scope=src/query/**;src/io/**")),
    );
    tightens("scope-removed", &query, &Change::Rules(&size("")));
}

/// Рост предела в байтах — та же ручка, что у предела строк; мера в байтах судит свою область.
#[test]
fn a_raised_byte_limit_is_a_loosening_and_a_lowered_one_is_not() {
    let bytes =
        |limit: usize, reach: &str| rules(&format!("r-bytes\tfile-bytes\tlimit={limit}{reach}"));
    let base = bytes(20_000, ",scope=src/**");
    loosens(
        "bytes-raised",
        &base,
        &Change::Rules(&bytes(30_000, ",scope=src/**")),
        "dacc.rules limit raised",
        &["r-bytes", "limit 20000 -> 30000"],
    );
    tightens(
        "bytes-lowered",
        &base,
        &Change::Rules(&bytes(10_000, ",scope=src/**")),
    );
    loosens(
        "bytes-scope-narrowed",
        &bytes(20_000, ",scope=src/**;tests/**"),
        &Change::Rules(&bytes(20_000, ",scope=src/**")),
        "dacc.rules scope narrowed",
        &["r-bytes", "removed `tests/**`"],
    );
    tightens(
        "bytes-scope-widened",
        &base,
        &Change::Rules(&bytes(20_000, ",scope=src/**;tests/**")),
    );
}

/// Каждая ослабленная ручка названа в одном отказе: члены, область и предел вместе.
#[test]
fn every_loosened_part_of_the_reach_is_named_in_one_refusal() {
    let from = size(",members=alpha;beta,scope=src/query/**;src/other/**");
    let to = rules("r-size\tfile-lines\tlimit=900,test_limit=500,members=alpha,scope=src/query/**");
    loosens(
        "reach-all-knobs",
        &from,
        &Change::Rules(&to),
        "dacc.rules limit raised",
        &[
            "limit 500 -> 900",
            "members narrowed",
            "removed `beta`",
            "scope narrowed",
            "removed `src/other/**`",
        ],
    );
}

/// Смена `file-lines` на `file-bytes` под тем же идентификатором — смена вида меры, как у
/// прочих мер: параметры разных мер не сравниваются.
#[test]
fn a_change_between_lines_and_bytes_is_a_loosening() {
    loosens(
        "kind-lines-to-bytes",
        &size(""),
        &Change::Rules(&rules("r-size\tfile-bytes\tlimit=500")),
        "dacc.rules measure changed",
        &["r-size", "file-lines -> file-bytes"],
    );
}

/// Разрешённый каталог номерных частей — исключение области (работа w-rule-part-numbered): новое
/// исключение ослабляет правило и требует трейлера, снятое исключение ужесточает, а смена меры —
/// ручка, которая уже есть.
#[test]
fn a_new_allowed_directory_for_numbered_parts_is_a_loosening() {
    let numbered = |reach: &str| rules(&format!("r-numbered\tno-numbered-parts\t{reach}"));
    let base = numbered("scope=**;!**/*_mutation_hardening_tests/**");
    loosens(
        "numbered-exclusion-added",
        &base,
        &Change::Rules(&numbered(
            "scope=**;!**/*_mutation_hardening_tests/**;!src/legacy/**",
        )),
        "dacc.rules scope narrowed",
        &["r-numbered", "added the exclusion `src/legacy/**`"],
    );
    tightens(
        "numbered-exclusion-removed",
        &base,
        &Change::Rules(&numbered("scope=**")),
    );
    loosens(
        "numbered-to-part-files",
        &base,
        &Change::Rules(&rules("r-numbered\tno-part-files")),
        "dacc.rules measure changed",
        &["r-numbered", "no-numbered-parts -> no-part-files"],
    );
}
