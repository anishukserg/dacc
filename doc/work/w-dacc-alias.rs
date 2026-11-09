use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-dacc-alias",
    title: NonEmptyStr::new("Алиас cargo dacc в дереве вместо cargo run и глобальной установки"),
    slice: crate::slice::s_ceremony_friction,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new("один глобальный бинарарь cargo-dacc служит всем проектам с разными закреплёнными версиями: в дереве dacc инструмент зовётся алиасом .cargo/config.toml, глобальная установка из дерева ломает проект пилота B с его закреплённой версией"),
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new(".cargo/config.toml дерева даёт алиас dacc = run -q --locked -p dacc-cli --: команды реестра в дереве зовутся cargo dacc без cargo run -q -p dacc-cli -- и не зависят от глобально установленного бинаря; хуки зовут инструмент прежним прямым путём."),
);
