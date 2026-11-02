use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-records-tier",
    title: NonEmptyStr::new("Коммит записей реестра проходит короткий ярус калитки"),
    slice: crate::slice::s_ceremony_friction,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_077),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Коммит из одних записей реестра и порождённого из них проходит ярус записей по решению 77, и вердикт его называет; путь вне списка, --commit-tier и gate_command ведут на обычный ярус коммита, приземление — на полный, и вердикт яруса записей принимает только этот же ярус того же дерева. Тест на каждый путь границы. Замер: медиана коммита записи плана и ревью до и после на настоящем дереве."),
);
