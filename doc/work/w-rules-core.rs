use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rules-core",
    title: NonEmptyStr::new("Крейт dacc-rules: лексер, меры, исключения, вердикт"),
    slice: crate::slice::s_rules_entry,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_060),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "dacc-rules только на std: лексер production-строк по тексту, меры размера файла, mod.rs, файлов-частей, тестового модуля в production-файле и числа pub mod, чтение списка исключений со строгим храповиком в обе стороны, детерминированный текст вердикта; тесты на каждую меру и каждую ошибку храповика; на дереве DACC вердикт совпадает с текущим тестом размера файла."
    ),
);
