//! Правила о форме дерева: единый код вердикта (технический проект `s-rules-entry`).
//!
//! Крейт без зависимостей. Его вызывают процедурный макрос `check_crate!()` и калитка, поэтому
//! вердикт у них один и тот же. Состав:
//!
//! - [`Measure`] — что измеряет правило; конструируется в `const`-контексте. У мер есть параметры
//!   пяти типов (предел, число, флаг, текст, список — [`Ty`]); схема мер [`SCHEMA`] одна для разбора,
//!   вывода проекции и скана записей. Разобранный вид — [`MeasureBuf`], ослабление параметра
//!   называет [`MeasureBuf::loosened_by`];
//! - [`Rule`] (мера, охват — члены и область — и тестовые пути), [`AllowEntry`] и разбор/вывод проекций `dacc.rules`
//!   и `dacc.allow`;
//! - [`members_fault`] — члены правила как шаблоны имён пакетов (`*`, `?`, `!` исключает): живость
//!   каждого элемента против членов снимка рабочего пространства, вход скана реестра;
//! - [`production_lines`] и [`is_test_file`] — собственный лексер production-строк;
//! - [`check_crate`] и [`check_member`] — обход каталога корневого файла крейта
//!   (`src/` или сам каталог крейта), его `tests/`, `benches/`, `examples/` и `build.rs` и строгий
//!   двусторонний храповик; второй знает имя члена и потому судит правила с `members`.
//!
//! Тексты вердикта и ошибок — английские (решение 19), комментарии кода — русские.
//!
//! ```
//! use dacc_rules::{production_lines, Measure};
//!
//! let text = "fn a() {}\n#[cfg(test)]\nmod t {\n    fn b() {}\n}\n";
//! assert_eq!(production_lines(text), Ok(1));
//! assert_eq!(Measure::NoModRs.kind(), "no-mod-rs");
//!
//! // Мера с параметрами: шаблон лексем в области, без тестового кода.
//! let forbidden = Measure::ForbiddenPattern {
//!     pattern: "std::env::var",
//!     scope: &["src/**", "!src/settings/**"],
//!     production_only: true,
//! };
//! assert_eq!(
//!     forbidden.params(),
//!     "pattern=std::env::var,scope=src/**;!src/settings/**,production_only=true"
//! );
//!
//! // Мера с пометкой рядом: у каждого `unsafe {` в пределах двух строк есть комментарий
//! // с текстом `SAFETY:`; известный долг файла — число вхождений без пометки.
//! let marker = Measure::MarkerNear {
//!     pattern: "unsafe {",
//!     marker: "SAFETY:",
//!     window: 2,
//!     scope: &["src/**"],
//!     production_only: true,
//! };
//! assert_eq!(marker.kind(), "marker-near");
//! assert_eq!(
//!     marker.params(),
//!     "pattern=unsafe {,marker=SAFETY:,window=2,scope=src/**,production_only=true"
//! );
//!
//! // Мера с требуемым атрибутом: корень крейта несёт его токен в токен, а запрет проверяет
//! // clippy; у меры нет области, известный долг корня — 0 или 1.
//! let attr = Measure::RequiredAttr {
//!     attr: "#![cfg_attr(not(test), deny(clippy::unwrap_used))]",
//! };
//! assert_eq!(attr.kind(), "required-attr");
//! assert_eq!(attr.scope(), None);
//!
//! // Мера с закреплёнными вхождениями: число `unsafe {` в каждом файле области записано в
//! // `dacc.allow` правила. `exact` требует равенства в обе стороны, `ratchet-down` — не больше
//! // закреплённого. Закрепление не долг; сам список в мере не лежит, поэтому параметров четыре.
//! let inventory = Measure::PatternInventory {
//!     pattern: "unsafe {",
//!     scope: &["src/**"],
//!     production_only: true,
//!     mode: "exact",
//! };
//! assert_eq!(inventory.kind(), "pattern-inventory");
//! assert_eq!(
//!     inventory.params(),
//!     "pattern=unsafe {,scope=src/**,production_only=true,mode=exact"
//! );
//!
//! // Мера графа: у каждого члена снимка рабочего пространства `lints=workspace`. Параметров и
//! // области нет; её судит скан реестра по снимку, а `check_crate` пропускает.
//! let graph = Measure::LintsInherited;
//! assert_eq!(graph.kind(), "lints-inherited");
//! assert_eq!(graph.params(), "");
//! assert!(graph.is_graph() && !Measure::NoModRs.is_graph());
//!
//! // Запрещённое ребро: член `dacc-core` не зависит от `dacc-cli`; пустой список видов — любой
//! // вид, причина обязательна. Тоже мера графа; известного долга у неё нет.
//! let edge = Measure::BannedEdges {
//!     from: "dacc-core",
//!     to: "dacc-cli",
//!     kinds: &[],
//!     reason: "the core stays below the tool",
//! };
//! assert_eq!(edge.kind(), "banned-edges");
//! assert!(edge.is_graph());
//!
//! // Граф без цикла: рёбра обычных и build-зависимостей членов не замыкаются в кольцо; dev-рёбра
//! // в проверку не входят. Пустой список видов — все три.
//! let cycles = Measure::Acyclic {
//!     kinds: &["normal", "build"],
//! };
//! assert_eq!(cycles.params(), "kinds=normal;build");
//! assert!(cycles.is_graph());
//!
//! // Build-скрипты только у названных членов: у остальных членов снимка `build=no`. Пустой
//! // список — build-скриптов нет ни у кого; перечень сам есть перечень разрешений, долга нет.
//! let scripts = Measure::BuildScripts {
//!     allowed: &["dacc-doc", "demo-doc"],
//! };
//! assert_eq!(scripts.kind(), "build-scripts");
//! assert_eq!(scripts.params(), "allowed=dacc-doc;demo-doc");
//! assert!(scripts.is_graph());
//! assert_eq!(
//!     edge.params(),
//!     "from=dacc-core,to=dacc-cli,kinds=,reason=the core stays below the tool"
//! );
//!
//! // Размер файла в байтах: весь файл как лежит на диске, без деления на production и тесты.
//! let bytes = Measure::FileBytes { limit: 40_000 };
//! assert_eq!(bytes.kind(), "file-bytes");
//! assert_eq!(bytes.params(), "limit=40000");
//!
//! // Номерные части `part_<цифры>.rs` — отдельная мера без параметров; каталог, где они законны,
//! // — исключение в области правила: `part_<буква>.rs` по-прежнему судит `NoPartFiles`.
//! let numbered = Measure::NoNumberedParts;
//! assert_eq!((numbered.kind(), numbered.params().as_str()), ("no-numbered-parts", ""));
//!
//! // Охват — члены и область — лежит в правиле, а не в мере: прежняя запись меры не меняется.
//! // Пустые члены — все члены, пустая область — все файлы.
//! use dacc_rules::{render_rules, Rule};
//! let rule = Rule::new("r-query-size", bytes.to_buf().expect("a valid measure"))
//!     .with_members(&["engine"])
//!     .with_scope(&["src/query/**"]);
//! assert!(rule.validate().is_ok());
//! assert_eq!(
//!     render_rules(&[rule]),
//!     "# порождено cargo dacc emit rules — не править\n\
//!      r-query-size\tfile-bytes\tlimit=40000,members=engine,scope=src/query/**\n"
//! );
//!
//! // Тестовые пути — третье поле правила: шаблоны, которые правило считает тестовыми вдобавок к
//! // встроенным (`tests/`, `tests.rs`, `*_tests.rs`). Их видят предел строк (тестовый предел),
//! // `TestLocality` и меры с шаблоном при `production_only`; прочие меры поле отказывают.
//! let lines = Measure::FileLines { limit: 500, test_limit: 1000 };
//! let rule = Rule::new("r-size", lines.to_buf().expect("a valid measure"))
//!     .with_tests(&["**/tests_*.rs", "**/test_*.rs", "**/*_tests/**"]);
//! assert!(rule.validate().is_ok());
//! assert_eq!(
//!     render_rules(&[rule]),
//!     "# порождено cargo dacc emit rules — не править\n\
//!      r-size\tfile-lines\tlimit=500,test_limit=1000,tests=**/tests_*.rs;**/test_*.rs;**/*_tests/**\n"
//! );
//! let inert = Rule::new("r-mod", Measure::NoModRs.to_buf().expect("a valid measure"))
//!     .with_tests(&["**/test_*.rs"]);
//! assert!(inert.validate().is_err());
//! ```

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 185 мест на 2026-12-15"
)]
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::assert_is_empty, reason = "LINT-DEBT: 62 места на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(
        clippy::assertions_on_result_states,
        reason = "LINT-DEBT: 13 мест на 2026-12-15"
    )
)]
#![expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(
        clippy::cast_possible_truncation,
        reason = "LINT-DEBT: 1 место на 2026-12-15"
    )
)]
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 28 мест на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 4 места на 2026-12-15"
)]
#![expect(clippy::indexing_slicing, reason = "LINT-DEBT: 76 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::integer_division, reason = "LINT-DEBT: 7 мест на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(
        clippy::items_after_statements,
        reason = "LINT-DEBT: 2 места на 2026-12-15"
    )
)]
#![cfg_attr(
    test,
    expect(
        clippy::let_underscore_must_use,
        reason = "LINT-DEBT: 1 место на 2026-12-15"
    )
)]
#![cfg_attr(
    test,
    expect(
        clippy::let_underscore_untyped,
        reason = "LINT-DEBT: 1 место на 2026-12-15"
    )
)]
#![expect(clippy::map_err_ignore, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::map_unwrap_or, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![cfg_attr(
    test,
    expect(clippy::match_bool, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![expect(clippy::match_same_arms, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::maybe_infinite_iter,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::missing_errors_doc, reason = "LINT-DEBT: 9 мест на 2026-12-15")]
#![expect(
    clippy::must_use_candidate,
    reason = "LINT-DEBT: 12 мест на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(
        clippy::needless_raw_string_hashes,
        reason = "LINT-DEBT: 19 мест на 2026-12-15"
    )
)]
#![expect(clippy::nonminimal_bool, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::range_plus_one, reason = "LINT-DEBT: 2 места на 2026-12-15")
)]
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 12 мест на 2026-12-15")]
#![cfg_attr(
    test,
    expect(clippy::similar_names, reason = "LINT-DEBT: 2 места на 2026-12-15")
)]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 16 мест на 2026-12-15")]
#![expect(clippy::too_many_lines, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "LINT-DEBT: 12 мест на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]

mod atom;
#[cfg(test)]
mod atom_tests;
mod attr;
#[cfg(test)]
mod attr_tests;
mod build_scripts;
#[cfg(test)]
mod build_scripts_tests;
mod check;
mod edges;
#[cfg(test)]
mod edges_tests;
mod forbidden;
mod gap;
mod glob;
#[cfg(test)]
mod glob_tests;
mod inventory;
#[cfg(test)]
mod inventory_tests;
mod judge;
mod lexer;
mod literal;
#[cfg(test)]
mod literal_tests;
mod live;
mod loosen;
#[cfg(test)]
mod loosen_alternation_tests;
#[cfg(test)]
mod loosen_gap_tests;
#[cfg(test)]
mod loosen_literal_tests;
#[cfg(test)]
mod loosen_tests;
mod marker;
#[cfg(test)]
mod marker_tests;
mod measure;
mod members;
#[cfg(test)]
mod param_tests;
mod params;
mod pattern;
#[cfg(test)]
mod pattern_alternation_tests;
#[cfg(test)]
mod pattern_gap_match_tests;
#[cfg(test)]
mod pattern_gap_parse_tests;
#[cfg(test)]
mod pattern_literal_match_tests;
#[cfg(test)]
mod pattern_literal_tests;
#[cfg(test)]
mod pattern_ratchet_controls_tests;
#[cfg(test)]
mod pattern_ratchet_property_tests;
#[cfg(test)]
mod pattern_ratchet_search_tests;
#[cfg(test)]
mod pattern_tests;
mod project;
mod reach;
#[cfg(test)]
mod reach_tests;
mod scan;
#[cfg(test)]
mod scan_tests;
mod shape;
#[cfg(test)]
mod test_paths_tests;
#[cfg(test)]
mod tests;
mod variant;
#[cfg(test)]
mod variant_literal_tests;
#[cfg(test)]
mod variant_tests;
mod walk;

pub use check::{check_crate, check_member, Verdict};
pub use loosen::Loosening;
pub use measure::{Measure, MeasureBuf, MeasureOf, Owned, Static, Storage};
pub use members::{members_fault, MembersFault};
pub use params::{MeasureSchema, ParamDef, Ty, Value, SCHEMA};
pub use project::{
    parse_allow, parse_rules, render_allow, render_rules, AllowEntry, Rule, PROJECTION_HEADER,
};
pub use scan::{is_test_file, production_lines};
