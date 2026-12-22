use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-build-dir-sweep",
    title: NonEmptyStr::new("Чистка каталогов сборки по журналу использования"),
    slice: crate::slice::s_1_2_0_build_dir_sweep,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_086),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Журнал used.tsv в каталоге сборки пополняется из JSON cargo после сборок dacc (шаги калитки и cargo dacc run) и при выключенной чистке; чистка по ключу dacc.toml sweep_keep_days (нет ключа — выключено) удаляет из профилей записи вида <имя>-<хэш>, не использованные за окно, в конце gate и run не чаще раза в час и по команде cargo dacc sweep [--dry-run]. Сбой чистки не меняет вердикт и код выхода; путь, ссылка, корень и занятый замок cargo — отказ или пропуск; каталоги без JSON и тестовой машины не чистятся (ограничение). Запись upgrade о ключе и команде, раздел README dacc-cli."),
);
