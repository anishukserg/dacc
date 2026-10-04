use dacc_core::NonEmptyStr;

dacc_knowledge::guarantee!("g-task-decision",
    promise: NonEmptyStr::new("A task references an existing decision."),
    attack: crate::anchor::attack_task_reference_deleted,
    control: crate::anchor::control_task_reference_live,
);
