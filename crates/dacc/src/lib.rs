//! The DACC facade crate: the public surface for a consumer — one `dacc`
//! dependency instead of `dacc-core`, `dacc-knowledge`, `dacc-work`, `dacc-scan`,
//! `dacc-access`, `dacc-journal`, `dacc-rules` and `dacc-derive`.
//!
//! The schema types, the typed references and the registration macros are all
//! re-exported (decision 36). A `macro_rules!` macro expands `$crate` to its
//! source crate by path, and that works without a direct dependency on the
//! source crate, so a registry is written against `dacc` alone. The one
//! exception is `date!`: it expands to `::chrono::NaiveDate`, so `chrono` stays
//! a dependency of the crate that calls it.
//!
//! # A registry on the facade alone
//!
//! The registry crate depends on `dacc` and `chrono`, and has `dacc` as a build
//! dependency — nothing else (decision 76):
//!
//! ```toml
//! [dependencies]
//! dacc = "1"
//! chrono = { version = "0.4", default-features = false, features = ["std"] }
//!
//! [build-dependencies]
//! dacc = "1"
//! ```
//!
//! `build.rs` scans the registry with [`emit_registry`] and, for the code
//! markup, [`emit_markup`] — the facade's own functions, not the ones of
//! `dacc-scan`: they make the generated code name the layer crates through the
//! hidden module `__layers` of this crate, because a registry that depends on
//! `dacc` alone cannot name `dacc_core` or `dacc_work`.
//!
//! ```ignore
//! fn main() {
//!     let manifest = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
//!     let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
//!     dacc::emit_registry(&manifest, &[manifest.as_path()], &out).unwrap();
//!     dacc::emit_markup(&manifest, &[manifest.as_path()], &out).unwrap();
//! }
//! ```
//!
//! `lib.rs` of the registry is two lines. `dacc-registry.rs` includes every file
//! the scan generates, so a file the scan adds later does not change `lib.rs`:
//!
//! ```ignore
//! dacc::check_crate!();
//! include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs"));
//! ```
//!
//! The records are written `dacc::work!(…)` and `use dacc::{…}`, and the code
//! markup is `#[dacc::doc_anchor(id = "…")]`. The sample that holds this form
//! frozen is `examples/frozen-facade` in the DACC repository.
//!
//! The lower-level emitters ([`emit_refs`], [`emit_anchors`], [`emit_derived`]
//! and the rest) keep the direct layer names: only [`emit_registry`] and
//! [`emit_markup`] choose the facade mode. A registry that depends on the layer
//! crates directly keeps calling `dacc_scan::emit_registry`, and the list of
//! `include!` lines in its `lib.rs` keeps working.
//!
//! The tree-shape rules are checked at compile time by one call in the crate
//! root: `dacc::check_crate!();`. It reads the workspace `dacc.rules` and the
//! crate's `dacc.allow`, and turns every line of the verdict into a compile
//! error (see `dacc-rules-macro`).

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

pub use dacc_access::{export_graph, export_slice, publish_channel, render_site, Site};
pub use dacc_core::{
    assure, axis, date, declare_channels, declare_taxonomy, nonempty, nonempty_str, taxon,
    AdmissionRef, AdrRef, AnchorId, BlastRadius, Channel, ComponentRef, DebtRef, DebtStatus,
    GuaranteeRef, IntakeRef, InvariantRef, LevelRef, LimitationRef, MemberRef, NonEmpty,
    NonEmptyStr, ObligationRef, ReviewRef, RfcRef, RuleRef, Severity, SliceRef, SupersededRef,
    Taxon, ThirdPartyRef, ThrustRef, UpgradeRef, WorkRef,
};
pub use dacc_derive::{doc_anchor, governed_by};
pub use dacc_journal::{
    fold, fold_sequence, parse_event, place_appended, read_dir, read_file, Event, Evidence,
    GateVerdict, Journal, Kind, Proof, Stage, Subject, Violation,
};
pub use dacc_knowledge::{
    adr, guarantee, invariant, review, rfc, ArchitectureDecision, ArchitectureDecisionOptional,
    Breaking, CommitSha, DocStatus, DomainSpecification, DomainSpecificationOptional, Enforced,
    Finding, FindingState, Guarantee, Invariant, InvariantOptional, InvariantStatus, Review,
    ReviewLink, ReviewOptional, Reviewed, Reviewer,
};
pub use dacc_rules::{Measure, MeasureBuf, MeasureOf, Owned, Static, Storage};
pub use dacc_rules_macro::check_crate;
pub use dacc_scan::{
    check_inline_links, emit_anchor_refs, emit_anchors, emit_derived, emit_refs, emit_spec_refs,
    extract_inline_links, scan_anchors, scan_decisions, scan_specs, AnchorMode, ScanError,
    ScannedAnchor, ScannedSlug,
};
pub use dacc_work::{
    accepted_limitation_unclaimed, admission, component, debt_is_open, intake, intakes_reconciled,
    level, limitation, limitation_lifecycle, limitation_status_class, limitations_declared,
    norms_reconciled, obligation, obligations_redeemed, radius_within_slice, rule,
    rule_discharges_live, slice, third_party, thrust, toil_radius_settled,
    toil_within_local_radius, upgrade, work, AdmissionProfile, AdmissionProfileOptional, Component,
    ComponentOptional, Conformance, ConformanceOptional, DebtDischarge, Discharge, Identity,
    InquiryOutcome, Intake, IntakeKind, IntakeOutcome, KnowledgeRef, Known, Level, Limitation,
    LimitationLifecycle, LimitationOptional, LimitationStatus, LimitationStatusClass, Obligation,
    ObligationOptional, Rating, Rights, Rule, RulesEntry, Slice, SliceOptional, ThirdParty,
    ThirdPartyOptional, Thrust, ThrustOptional, Upgrade, UpgradeAction, UpgradeOptional, WorkItem,
    WorkItemOptional, WorkOrigin, WorkState,
};

/// Scans the registry in `registry_dir` and writes every generated file into `out_dir`,
/// including `dacc-registry.rs`, the one file a registry crate includes.
///
/// This is `dacc_scan::emit_registry` with the facade mode: the generated code names the layer
/// crates through the hidden module `__layers` of this crate, so the registry needs no
/// dependency on them. The direct `dacc_scan::emit_registry` keeps the layer names as they were.
/// It writes labelled empty defaults for `anchors.rs` and `governed.rs` when they are not there; the
/// files of [`emit_markup`] replace them, whichever of the two calls comes first, and a file the
/// project wrote itself is left alone.
///
/// # Errors
///
/// A [`ScanError`] names the file and the reason, as `dacc_scan::emit_registry` does; so does
/// generated text that cannot be lexed for the rewrite of the layer names.
pub fn emit_registry(
    registry_dir: &std::path::Path,
    src_dirs: &[&std::path::Path],
    out_dir: &std::path::Path,
) -> Result<(), ScanError> {
    dacc_scan::emit_registry_facade(registry_dir, src_dirs, out_dir)
}

/// Scans `src_dirs` for `#[doc_anchor]` and `#[governed_by]` and writes `anchors.rs` and
/// `governed.rs` into `out_dir`, in the facade mode (see [`emit_registry`]).
///
/// # Errors
///
/// A [`ScanError`] names the file, the line and the reason, as `dacc_scan::anchors::emit_markup`
/// does.
pub fn emit_markup(
    registry_dir: &std::path::Path,
    src_dirs: &[&std::path::Path],
    out_dir: &std::path::Path,
) -> Result<(), ScanError> {
    dacc_scan::anchors::emit_markup_facade(registry_dir, src_dirs, out_dir)
}

/// The layer crates the generated code names, held for registries that depend on `dacc` alone.
/// The facade mode of [`emit_registry`] and [`emit_markup`] rewrites `dacc_core::X` to
/// `::dacc::__layers::dacc_core::X`. Not a public surface: the module is the generated code's.
#[doc(hidden)]
pub mod __layers {
    pub use dacc_core;
    pub use dacc_knowledge;
    pub use dacc_work;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Фасад переэкспортирует имена слоёв: один `use dacc::…` вместо набора.
    #[test]
    fn facade_reexports_the_public_surface() {
        let title = NonEmptyStr::new("заголовок");
        assert_eq!(title.as_str(), "заголовок");
        assert_eq!(DocStatus::Active, DocStatus::Active);
        assert_eq!(Breaking::No, Breaking::No);
        let toil = WorkOrigin::Toil {
            justification: NonEmptyStr::new("рутина"),
        };
        assert!(toil.lands_code());
    }

    /// Сверка радиуса Toil с состоянием работы названа на фасаде рядом с прежней, без состояний
    /// (дефект, работа w-toil-landed-radius): реестр на одном фасаде зовёт её по пути `__layers`,
    /// а проект, собирающий утверждения сам, — по имени фасада.
    #[test]
    fn facade_names_the_toil_radius_check_that_reads_the_state() {
        let _: fn(&WorkItem, &[(WorkRef, WorkState)]) -> bool = toil_radius_settled;
        let _: fn(&WorkItem) -> bool = toil_within_local_radius;
    }
}
