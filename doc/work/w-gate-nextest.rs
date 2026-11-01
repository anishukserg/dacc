use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-nextest",
    title: NonEmptyStr::new("Шаг тестов калитки через cargo nextest"),
    slice: crate::slice::s_gate_speed,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_074),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Шаг test калитки запускает cargo nextest run по всем целям всех членов без остановки на первом провале и с закреплённым Cargo.lock; без cargo-nextest калитка отказывает кодом, без отката на cargo test; отказ шага показывает digest; время шага на дереве DACC замерено до и после и названо в коммите; запись upgrade называет новое требование для продукта без gate_command; CI и пробные проекты тестов настроены так, чтобы калитка работала с тем же требованием."),
);
