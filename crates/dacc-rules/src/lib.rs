//! Правила о форме дерева: единый код вердикта (технический проект `s-rules-entry`).
//!
//! Крейт без зависимостей. Его вызывают процедурный макрос `check_crate!()` и калитка, поэтому
//! вердикт у них один и тот же. Состав:
//!
//! - [`Measure`] — что измеряет правило; конструируется в `const`-контексте;
//! - [`Rule`], [`AllowEntry`] и разбор/вывод проекций `dacc.rules` и `dacc.allow`;
//! - [`production_lines`] и [`is_test_file`] — собственный лексер production-строк;
//! - [`check_crate`] — обход каталога корневого файла крейта
//!   (`src/` или сам каталог крейта) и его `tests/` и строгий двусторонний храповик.
//!
//! Тексты вердикта и ошибок — английские (решение 19), комментарии кода — русские.
//!
//! ```
//! use dacc_rules::{production_lines, Measure};
//!
//! let text = "fn a() {}\n#[cfg(test)]\nmod t {\n    fn b() {}\n}\n";
//! assert_eq!(production_lines(text), Ok(1));
//! assert_eq!(Measure::NoModRs.kind(), "no-mod-rs");
//! ```

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

mod check;
mod lexer;
mod measure;
mod project;
mod scan;
#[cfg(test)]
mod tests;

pub use check::{check_crate, Verdict};
pub use measure::Measure;
pub use project::{
    parse_allow, parse_rules, render_allow, render_rules, AllowEntry, Rule, PROJECTION_HEADER,
};
pub use scan::{is_test_file, production_lines};
