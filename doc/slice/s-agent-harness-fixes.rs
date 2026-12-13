use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-harness-fixes",
    title: NonEmptyStr::new("Правки обвязки агента: check не даёт ложного OK на каталоге, карточка ревьюера несёт замечания брифа"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Обёртки tools/agent и карточки ролей держат контракт штаба: tools/agent/check на пути каталога проверяет пакет, в котором каталог лежит, или все пакеты под ним, а корень репозитория берёт всё рабочее пространство, и ответ CHECK: OK (no crate touched) остаётся только для путей без крейтов; карточка ревьюера tools/agent/card-reviewer.md не больше 1 КБ и несёт замечания брифа: мок там, где можно взять фейк или настоящий объект, и новый инвариант без property-теста. Работа: w-agent-harness-fixes."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Local,
);
