use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-grant-landed-by-work",
    title: NonEmptyStr::new("Выдача прав коммитом приземлённой работы входит в силу"),
    slice: crate::slice::s_1_1_0_landing_commits,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Права в силе — права дерева до коммита плюс приземлённые выдачи; выдача, чей коммит принадлежит приземлённой работе, приземлена, а приземление без путей (решение 79) приземляет каждый коммит работы; выдача права коммитом работы, приземлённой так, в силу не входит, и приземление следующей работы отказывает кодом unlanded-grant.") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Выдача права и перенос admission_approved_through входят в силу, если их коммит приземлён: назван событием landed, внёс приземление self или принадлежит работе, приземлённой держателем loosen с путями или без (commit = self или хэш; коммиты работы по трейлеру до приземления). Приземление, которое права не судило — начальное, без исполнителя, восстановленное из истории или от профиля без loosen в правах родителя, — покрывает только названный коммит. Слияние вносит выдачу или перенос границы, только если расширяет их против каждого родителя; такую выдачу приземляет work land --commit держатель loosen, а диапазонная проверка сообщений требует Dacc-Loosen. Не приземлённая выдача, выдача после приземления работы и выдача коммитом чужой работы остаются в отказе. Тесты grant_landed_by_work и grant_landed_by_merge."),
);
