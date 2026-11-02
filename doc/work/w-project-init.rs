use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-project-init",
    title: NonEmptyStr::new("Реестр заводится одной командой cargo dacc init"),
    slice: crate::slice::s_project_start,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_075),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc init в дереве Rust-проекта без реестра создаёт крейт реестра — члена рабочего пространства, dacc.toml, AGENTS.md и первую работу; отказы решения 75 ничего не пишут, --dry-run называет те же пути; отсутствующий каталог реестра, кроме adr, считается пустым. Тест проходит весь путь на настоящем временном проекте с путевой заменой крейтов: init, чистые fmt и status, зелёная калитка, приземление напечатанной командой, hooks install, следующий коммит; проект с закреплением компилятора ниже минимальной версии получает отказ. README и DACC.md показывают этот путь."),
);
