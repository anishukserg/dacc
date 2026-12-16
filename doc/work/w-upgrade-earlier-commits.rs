use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-upgrade-earlier-commits",
    title: NonEmptyStr::new("Текст перехода 1.2: ранние коммиты работы и защищённые файлы"),
    slice: crate::slice::s_1_2_0_day_fixes,
    origin: WorkOrigin::Request(crate::intake::i_upgrade_earlier_commits),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Запись doc/upgrade/u-1-2-0-quality-files.rs называет: посадка судит все коммиты работы, включая сделанные до обновления на 1.2; работа, чей коммит создал, удалил, переименовал или изменил ныне защищённый файл (по имени, из quality_files, таблицу lints), сажается только правом loosen, подписи не нужно, если loosen_requires_signature не задан; переписывать историю не требуется. Блок Upgrade notes в CHANGELOG и upgrade-steps.txt перепорождены emit all. Тексты 1.1.0 не тронуты."),
);
