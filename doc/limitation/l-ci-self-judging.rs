use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-ci-self-judging",
    title: NonEmptyStr::new("CI доверяет калитке проверяемого дерева и глушит сбои"),
    violated: NonEmptyStr::new(
        "CI проверяет изменение независимо от кода калитки в проверяемом дереве, а информационные задания не глушат сбои инструментов и закрепляют их версии."
    );
    status: LimitationStatus::Resolved(crate::work::w_ci_hardening)
);
