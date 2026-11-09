use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-1-1-0-limitation-resolved",
    title: NonEmptyStr::new("Групповая отметка Resolved у ограничений с приземлёнными работами"),
    slice: crate::slice::s_1_1_0_limitation_lifecycle,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("Ограничения реестра остались Live после приземления объявляющих работ: до решения 78 у записи не было состояния «снято», и реестр завышает число открытых границ. Перенос механический: смысл записей и код инструмента не меняются.") },
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Семьдесят записей limitation!, все объявляющие работы которых приземлены, несут статус Resolved(работа, довершившая текст violated); пять записей с неприземлённой объявляющей работой остаются Live, принятая l-review-binding-history не тронута. Реестр после переноса: 70 снятых, 5 живых, 1 принятое. Перенос выполнен одноразовым генератором, в инструмент он не поставлен."),
);
