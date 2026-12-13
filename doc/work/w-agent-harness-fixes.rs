use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agent-harness-fixes",
    title: NonEmptyStr::new("Правки обвязки агента: check на каталоге без ложного OK, строка замечаний в карточке ревьюера"),
    slice: crate::slice::s_agent_harness_fixes,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("бриф штаба 2026-12-13: правка обвязки агента вне кода продукта, без архитектурного следа; check — тонкая обёртка в tools/agent, крейты продукта не меняются") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("tools/agent/check на пути каталога проверяет пакет, внутри которого каталог лежит (поиск вверх от самого каталога), все пакеты под каталогом, если он сам вне пакета, или всё рабочее пространство для корня; CHECK: OK (no crate touched) остаётся для путей без крейтов, файлы и несуществующие пути ведут себя как раньше. Карточка tools/agent/card-reviewer.md несёт замечание брифа: мок там, где можно взять фейк или настоящий объект; новый инвариант без property-теста; размер не больше 1 КБ."),
);
