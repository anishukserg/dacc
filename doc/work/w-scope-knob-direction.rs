use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-scope-knob-direction",
    title: NonEmptyStr::new("Сужение области — ослабление, расширение — нет"),
    slice: crate::slice::s_rules_parity,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Ослабление храповика требует трейлера Dacc-Loosen и права loosen (решение 61); сужение области правила — ослабление, а оно проходит без трейлера.") },
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Сужение области правила (снятый шаблон включения, добавленное исключение, меньше членов) — ручка ослабления scope narrowed, требующая Dacc-Loosen; расширение области и членов, ввод области у правила без неё — ужесточение без трейлера; изменённые шаблоны без отношения вложенности — ослабление (консервативно); у ForbiddenPattern, MarkerNear и PatternInventory; тест, красный до исправления: сужение области без трейлера принимается."),
);
