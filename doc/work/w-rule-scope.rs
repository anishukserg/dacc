use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-scope",
    title: NonEmptyStr::new("Область и мера в байтах у замеров"),
    slice: crate::slice::s_rules_generic,
    origin: WorkOrigin::Request(crate::intake::i_rule_scope),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("У каждого замера область scope (шаблоны путей от корня члена); FileLines получает предел в байтах; сужение области — ужесточение, расширение — ручка; тест на двух областях с разными пределами."),
);
