use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-record-id-check",
    title: NonEmptyStr::new("Идентификатор записи сверяется с файлом"),
    slice: crate::slice::s_registry_integrity,
    origin: WorkOrigin::Divergence {
        specification: crate::rfc::rfc_2026_001,
        limitation: crate::limitation::l_record_id_unchecked,
    },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "Скан порождает утверждение равенства литерала id и имени файла для каждого вида записи; not_abandoned для ненайденного id отказывает; ScanError::IdMismatch порождается сканом или удалён; атака с кодом ошибки и позитивный контроль."
    ),
);
