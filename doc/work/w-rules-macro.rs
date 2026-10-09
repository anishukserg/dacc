use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rules-macro",
    title: NonEmptyStr::new("Макрос check_crate!() для корня продуктового крейта"),
    slice: crate::slice::s_rules_entry,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_060),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new(
        "dacc-rules-macro даёт check_crate!(): файл вызова через Span::local_file, вердикт dacc-rules, compile_error с путём и действием, проекции подключены через include_bytes!; ни одного cargo::warning; фасад реэкспортирует макрос; интеграционный тест на крейте-фикстуре: нарушение не компилируется, исправление компилируется."
    ),
);
