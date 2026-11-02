use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-registry-one-include",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("a registry can depend on the facade dacc alone and include everything the scan generates with one line, while the old form with the layer crates and the list of includes builds as before"),
    how: NonEmptyStr::new(
        "optional: the registry builds as before with the layer crates as dependencies and the list of include! lines. To take the new form: keep only dacc and chrono under dependencies and dacc under build-dependencies; in build.rs call dacc::emit_registry, then dacc::emit_markup, in place of the dacc_scan ones; in lib.rs replace the include! list with include!(concat!(env!(\"OUT_DIR\"), \"/dacc-registry.rs\")); in the records write dacc::work! and use dacc::{...} in place of dacc_work::work! and use dacc_core::{...}. The facade also exports doc_anchor, governed_by, Measure and KnowledgeRef. Sample: examples/frozen-facade"
    );
    action: UpgradeAction::None,
);
