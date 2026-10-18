use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rule-scope",
    title: NonEmptyStr::new("Область и мера в байтах у замеров"),
    slice: crate::slice::s_rules_generic,
    origin: WorkOrigin::Request(crate::intake::i_rule_scope),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Правило получает охват: члены (имена пакетов из снимка рабочего пространства) у мер, что судят крейт, и область (шаблоны путей от корня члена) у мер без собственной области; предел в байтах — отдельная мера FileBytes; сужение охвата — ручка ослабления, расширение — ужесточение; тест на двух областях с разными пределами."),
);
