use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-trial-refusals",
    title: NonEmptyStr::new("Находки пробного перевода: инструмент называет следующий шаг"),
    slice: crate::slice::s_release_1_1_0,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new("пробный перевод пилота B потратил около 8 минут из 39 на разбор отказов, которые называли не тот шаг, и коммит с работой в закрытом срезе сломал сборку незаметно для commit и status"),
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc --version называет инструмент и закрепление дерева; work new отказывает работе в закрытом срезе, называет все недостающие флаги разом и читает радиус без учёта регистра, отказывает работе Toil выше Local; совет unlanded-grant различает незаданную границу и непосаженную выдачу; совет no-paths-listed у work done называет work done; совет check_crate называет, как освободить член; отказ ссылки в прозе называет и переписывание прозы. README называет путь обновления существующего реестра, а запись u-1-0-0-workspace-components размечена None."),
);
