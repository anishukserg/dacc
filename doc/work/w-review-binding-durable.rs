use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-review-binding-durable",
    title: NonEmptyStr::new("Ревью называет коммит истории: приземление проверяемо на чистом клоне"),
    slice: crate::slice::s_1_1_0_review_durable,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Приземление, опирающееся на ревью, названное висячим снимком, не проверяется на чистом клоне: пере-проверка в pre-push и CI отказывает review-stale") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Приземление, чьё ревью читало коммит вне истории приземляемого коммита (висячий снимок), отказано кодом review-not-durable при work land, work done и пересмотре в pre-push и CI; work done без путей на чистом дереве создаёт коммит приземления, несущий только журнал, а команда review snapshot называет снимок читаемым, но не приземляемым. Нарушенное обещание — приземление проверяемо третьей стороной — исполняется."),
);
