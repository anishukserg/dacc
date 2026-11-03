use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-toil-landed-radius",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the norm \"a Toil work declares a radius no higher than Local\" judges a work that is not landed yet: a Toil work with a radius above Local that is landed, landed from history or abandoned no longer fails the build of the registry (E0080), and emit_registry generates for each work dacc_work::toil_radius_settled(&w::WORK, WORK_STATES) instead of dacc_work::toil_within_local_radius(&w::WORK); the message is the same, \"dacc: the Toil work <ident> declares a radius above Local\""),
    how: NonEmptyStr::new(
        "nothing to change: do not lower the radius of landed Toil works (the earlier advice to lower the radius of landed works no longer applies); their records stay as landed and cargo dacc metrics keeps counting their radius. A new Toil work above Local is refused as before: a planned or started one fails the build, so the commit hook and work done refuse it (work done builds the tree of the future commit, where the landing events of the work are not written yet). A build.rs assembled from separate scan functions keeps dacc_scan::plan::emit_toil_checks, which judges every Toil work in any state; emit_unsettled_toil_checks needs the WORK_STATES that emit_registry generates"
    );
    action: UpgradeAction::None,
);
