//! The access layer: export the compiled registry to a machine format (JSON)
//! and a context format (XML).
//!
//! The projection is produced from the compiled registry, not by parsing the
//! sources again, so it cannot drift from the code. The projection does not store
//! the contract: the normative text lives only in the registry, and the site, the
//! roadmap and the export are generated views, not a second carrier. The
//! serializers write the string by hand, with no external dependencies.
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::excessive_nesting, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 30 мест на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(clippy::map_unwrap_or, reason = "LINT-DEBT: 1 место на 2026-12-15")
)]
#![expect(
    clippy::missing_errors_doc,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::must_use_candidate,
    reason = "LINT-DEBT: 3 места на 2026-12-15"
)]
#![expect(
    clippy::uninlined_format_args,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    missing_debug_implementations,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![cfg_attr(
    test,
    expect(unused_qualifications, reason = "LINT-DEBT: 7 мест на 2026-12-15")
)]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

pub mod channel;
pub mod json;
pub mod markdown;
pub mod xml;

pub use channel::{publish_channel, ChannelDocuments};
pub use json::export_graph;
pub use markdown::{render_site, Site};
pub use xml::export_slice;
