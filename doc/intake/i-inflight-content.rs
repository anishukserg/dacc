use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-inflight-content",
    title: NonEmptyStr::new("Калитка коммита молчит про контент in-flight работы: правки до ревью делают приземление перебазированием"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Кейс w-cfg-test-stmt (2026-10-28): четыре контентных коммита started-работы прошли калитку коммита беспрепятственно, а приземление после закрывающего ревью потребовало перебазирования истории — воронка ревью и ритуал приземления разъехались"),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 10, 28),
    due: date!(2026, 11, 28),
    outcome: IntakeOutcome::BecameWork(crate::work::w_inflight_content_guard),
);
