use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-records-frozen-form",
    title: NonEmptyStr::new("Форма записей заморожена образцом"),
    slice: crate::slice::s_release_compat,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_076),
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Макросы записей принимают новые поля только необязательными: обязательные поля остаются в литерале структуры, необязательные идут секцией после `;`; у rule!, intake! и guarantee! порядок полей закреплён, и новое поле у них — новая ветвь макроса. Перечисления записей помечены non_exhaustive, кроме WorkOrigin и DocStatus, которые инструмент разбирает исчерпывающе в другом крейте. Замороженный образец реестра в тестах держит записи всех видов в форме 1.1: новое обязательное поле в любом макросе ломает сборку образца, и порча это показывает. Существующие записи DACC не меняются."),
);
