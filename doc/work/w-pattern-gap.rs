use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-pattern-gap",
    title: NonEmptyStr::new("Ограниченный разрыв в шаблоне"),
    slice: crate::slice::s_rules_language,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_070),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Не больше N токенов между частями шаблона, N обязателен и ограничен; разрыв не пересекает ; и не выходит из своей скобочной группы; храповик: короче разрыв — строже; тест на двух гейтах AngaraBase (tde_no_swallow_guard, test_assert_quality)."),
);
