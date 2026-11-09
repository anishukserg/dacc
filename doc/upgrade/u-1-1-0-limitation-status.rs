use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-limitation-status",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a limitation! record has a life cycle: the optional status field (status: LimitationStatus::Live, LimitationStatus::Accepted(NonEmptyStr) or LimitationStatus::Resolved(WorkRef), default Live) is the one state of the record, Resolved names the work that removed the divergence, and cargo dacc ls limitation shows the three states. The registry build checks it against the journal, one assertion per limitation: a Live limitation whose declaring works have all landed is refused (mark it Resolved), and so is Resolved(w) when w has not landed or does not declare the limitation"
    ),
    how: NonEmptyStr::new(
        "for every live limitation (no section or status: LimitationStatus::Live) whose declaring Divergence works are all landed, add the section naming the work that removed it: limitation!(\"l-x\", title: ..., violated: ...; status: LimitationStatus::Resolved(crate::work::w_fix_x)); — dacc_work::LimitationStatus with the layers, dacc::LimitationStatus on the facade. Name a work landed with the Divergence or Defect origin: landing those requires a red-before proof, whether the test was sufficient the status does not say. A limitation fixed before the journal has no proof to name: mark it by the landed work if its record exists, else declare the gap or accept it. One still waiting for work stays Live; one never to be fixed is Accepted (u-1-1-0-limitation-accepted). Without it the build refuses each stale record by name. See adr-2026-078"
    );
    action: UpgradeAction::Required,
);
