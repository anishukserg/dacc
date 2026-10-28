use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-inflight-content-guard",
    title: NonEmptyStr::new("Калитка называет контент in-flight работы в ответе коммита"),
    slice: crate::slice::s_ceremony_friction,
    origin: WorkOrigin::Request(crate::intake::i_inflight_content),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc commit, получивший контентные пути started-работы, отвечает именем работы и порядком: снимок ревью до правки или приземление одним коммитом; молчаливого прохождения нет — тест на воспроизведении кейса w-cfg-test-stmt; форма ответа (предупреждение или отказ) и её ручка записаны решением работы."),
);
