use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-rule-scope",
    title: NonEmptyStr::new("rule! задаёт один предел на все члены и меряет строки: предел по каталогу и размер в байтах не выражаются"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Переход пилота nerpa на клоне (работа w-pilot-upgrade-guide, 2026-10-18)"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 18),
    due: date!(2026, 11, 15),
    outcome: IntakeOutcome::BecameWork(crate::work::w_rule_scope),
);
