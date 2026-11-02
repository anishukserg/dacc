use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-emit-all-regen",
    title: NonEmptyStr::new("emit all перепорождает всё порождаемое"),
    slice: crate::slice::s_ceremony_friction,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new("с 2026-10-18 агенты вызвали emit и его подкоманды 168 раз, 0,8 ч ожидания, и отдельно запускали regen_command руками, чтобы тест свежести сайта не краснел"),
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("cargo dacc emit all пишет директивы, снимок рабочего пространства, проекции правил, блок CHANGELOG и запускает regen_command, а --check сверяет всё это, кроме regen_command: чужую команду --check не запускает, потому что она может писать файлы; после неё cargo dacc status не называет ничего устаревшим."),
);
