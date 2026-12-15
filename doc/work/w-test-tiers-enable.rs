use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-test-tiers-enable",
    title: NonEmptyStr::new("Ярус коммита самого dacc: ключ профиля тестов в dacc.toml, посадка правом loosen владельца"),
    slice: crate::slice::s_1_2_0_test_speed,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Methodology),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("После посадки w-test-tiers ключ профиля тестов яруса коммита, введённый ею, задан в dacc.toml самого dacc и называет профиль fast из .config/nextest.toml. Коммит несёт трейлер Dacc-Loosen с ручкой ввода ключа; работу сажает владелец правом loosen. В сдаче — время калитки коммита на дереве dacc до и после ключа и число тестов вне профиля из вердикта."),
);
