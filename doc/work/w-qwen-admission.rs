use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-qwen-admission",
    title: NonEmptyStr::new("Профиль a-qwen: допуск исполнителя машинного канала"),
    slice: crate::slice::s_agent_executor,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new("выдача права приземления профилю исполнителя, который строит машинный канал: регистрация по решению 61, ослабление одобряет держатель права loosen"),
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Запись admission! a-qwen — агент Qwen Code (модель z-ai/glm-5.3) с правами авторства и приземления, без права ослабления и необратимого исполнения; коммит выдачи несёт трейлер Dacc-Loosen и приземляется держателем права loosen; исполнитель объявляется переменной DACC_EXECUTOR."),
);
