//! The access layer: export the compiled registry to a machine format (JSON)
//! and a context format (XML).
//!
//! The projection is produced from the compiled registry, not by parsing the
//! sources again, so it cannot drift from the code. The projection does not store
//! the contract: the normative text lives only in the registry, and the site, the
//! roadmap and the export are generated views, not a second carrier. The
//! serializers write the string by hand, with no external dependencies.

pub mod channel;
pub mod json;
pub mod markdown;
pub mod xml;

pub use channel::{publish_channel, ChannelDocuments};
pub use json::export_graph;
pub use markdown::{render_site, Site};
pub use xml::export_slice;
