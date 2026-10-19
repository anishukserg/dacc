use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-pattern-alternation",
    title: NonEmptyStr::new("Альтернативы в шаблоне"),
    slice: crate::slice::s_rules_language,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_070),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Шаблон — варианты через | верхнего уровня, \\| — знак кода; самый длинный вариант в позиции, без перекрытий; ручка pattern changed, если какой-то прежний вариант не ловится новым; тест на layering AngaraBase одним правилом."),
);
