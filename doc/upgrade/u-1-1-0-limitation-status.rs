use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-limitation-status",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "a limitation! record has a life cycle: the optional status field (status: LimitationStatus::Live, LimitationStatus::Accepted(NonEmptyStr) or LimitationStatus::Resolved(WorkRef), default Live) is the one state of the record, and the registry does not build while a live limitation is declared only by landed Divergence work: mark such limitations Resolved with the work that removed the divergence, or declare new work. A Resolved(w) reference requires the work to be landed with the Divergence or Defect origin"
    ),
    how: NonEmptyStr::new(
        "for every live limitation (no section or status: LimitationStatus::Live) whose declaring Divergence works are all landed, add the section naming the work that removed it: limitation!(\"l-x\", title: ..., violated: ...; status: LimitationStatus::Resolved(crate::work::w_fix_x)); — dacc_work::LimitationStatus with the layers, dacc::LimitationStatus on the facade. The named work must be landed with the Divergence or Defect origin; landing those requires a red-before proof, so a new resolution stands behind one — whether the test was sufficient, the status does not say. A limitation fixed before the journal began has no proof to name: mark it by the landed work if its record exists, else declare the gap or accept it. One still waiting for work stays Live; one never to be fixed is Accepted (u-1-1-0-limitation-accepted). cargo dacc ls limitation --status resolved lists them. See adr-2026-078"
    );
    action: UpgradeAction::Required,
);
