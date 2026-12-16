use dacc_core::{date, NonEmptyStr};
use dacc_work::{IntakeKind, IntakeOutcome};

dacc_work::intake!("i-upgrade-earlier-commits",
    title: NonEmptyStr::new("Текст перехода 1.2 молчит про ранние коммиты работы и защищённые файлы"),
    kind: IntakeKind::Request,
    source: NonEmptyStr::new("Посадка w-inflight-content-guard 2026-12-16 отказала loosen-denied: плановый коммит 118483a (2026-10-28) с трейлером этой работы создал .cargo/config.toml (алиас дерева); с 1.2 создание защищённого файла — ручка, а посадка судит все коммиты работы, включая сделанные до обновления. Запись u-1-2-0-quality-files об этом не говорит; проект, обновившийся посреди такой работы, получит отказ без объяснения в руководстве перехода."),
    owner: crate::admission::a_maintainer,
    opened: date!(2026, 12, 16),
    due: date!(2027, 1, 16),
    outcome: IntakeOutcome::BecameWork(crate::work::w_upgrade_earlier_commits),
);
