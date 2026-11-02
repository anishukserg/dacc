//! The DACC facade crate: the public surface for a consumer — one `dacc`
//! dependency instead of `dacc-core`, `dacc-knowledge`, `dacc-work`, `dacc-scan`,
//! `dacc-access`, `dacc-journal`.
//!
//! The schema types, the typed references and the registration macros are all
//! re-exported (decision 36). A `macro_rules!` macro expands `$crate` to its
//! source crate by path, and that works without a direct dependency on the
//! source crate, so a registry is written against `dacc` alone. The one
//! exception is `date!`: it expands to `::chrono::NaiveDate`, so `chrono` stays
//! a dependency of the crate that calls it.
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
    Taxon, ThrustRef, UpgradeRef, WorkRef,
};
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
pub use dacc_rules_macro::check_crate;
pub use dacc_scan::{
    check_inline_links, emit_anchor_refs, emit_anchors, emit_derived, emit_refs, emit_registry,
    emit_spec_refs, extract_inline_links, scan_anchors, scan_decisions, scan_specs, AnchorMode,
    ScanError, ScannedAnchor, ScannedSlug,
};
pub use dacc_work::{
    admission, component, debt_is_open, intake, intakes_reconciled, level, limitation,
    limitations_declared, norms_reconciled, obligation, obligations_redeemed, radius_within_slice,
    rule, rule_discharges_live, slice, thrust, toil_within_local_radius, upgrade, work,
    AdmissionProfile, AdmissionProfileOptional, Component, ComponentOptional, Conformance,
    ConformanceOptional, DebtDischarge, Discharge, Identity, InquiryOutcome, Intake, IntakeKind,
    IntakeOutcome, Known, Level, Limitation, LimitationOptional, Obligation, ObligationOptional,
    Rights, Rule, RulesEntry, Slice, SliceOptional, Thrust, ThrustOptional, Upgrade,
    UpgradeOptional, WorkItem, WorkItemOptional, WorkOrigin, WorkState,
};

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
}
