use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-pattern-gap",
    title: NonEmptyStr::new("Ограниченный разрыв в шаблоне"),
    slice: crate::slice::s_rules_language,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_070),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Не больше N токенов между частями шаблона, запись ..N, N обязателен, от 1 до 64; разрыв не пересекает ; и сбалансирован по скобкам; храповик: разрыв не короче прежнего ловит не меньше и ручки не требует, более короткий — ручка pattern changed; тест на двух гейтах AngaraBase (tde_no_swallow_guard, test_assert_quality)."),
);
