use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-limitation-status",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a limitation! record has a life cycle: the optional status field (status: LimitationStatus::Live, LimitationStatus::Accepted(NonEmptyStr) or LimitationStatus::Resolved(WorkRef), default Live) is the one state of the record, Resolved names the work that removed the divergence, and cargo dacc ls limitation shows the three states. The registry build judges the state against the journal, one assertion per limitation, and refuses: Live when a declaring Divergence work has landed and none is planned or started; Resolved(w) when w has not landed, was abandoned, or is neither a Divergence work naming the limitation nor a Defect; and Resolved(w) while a declaring Divergence work is planned or started (the record stays Live until it lands or is dropped; the interim form of this release built it). A Defect has no field naming the limitation, so the build does not check that a landed Defect belongs to it. Live with no declaring work, or only dropped ones, is not refused by this check"
    ),
    how: NonEmptyStr::new(
        "for every live limitation (no section or status: LimitationStatus::Live) with a landed declaring Divergence work and none in flight, add the section naming the work that removed it: limitation!(\"l-x\", title: ..., violated: ...; status: LimitationStatus::Resolved(crate::work::w_fix_x)); — dacc_work::LimitationStatus with the layers, dacc::LimitationStatus on the facade. Name a landed work of the Divergence or Defect origin (a red-before proof was required; nothing checks that the test was sufficient, or that a Defect belongs to the limitation). A work landed before the journal has no events, counts as planned, and its stale record builds silently: record the landing first, cargo dacc journal import --work <basis> --land <w>, then mark it. One still waiting for work stays Live; one never to be fixed is Accepted (u-1-1-0-limitation-accepted). See adr-2026-078"
    );
    action: UpgradeAction::Required,
);
