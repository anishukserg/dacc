use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-agent-harness",
    title: NonEmptyStr::new("Обвязка агента портфеля: четыре команды tools/agent, карточки ролей, директива без призывов"),
    thrust: crate::thrust::t_agent_channel,
    outcome: NonEmptyStr::new(
        "Агент в дереве dacc проверяет и коммитит четырьмя командами контракта портфеля владельца (решение портфеля D-006.4): tools/agent/check [пути] — fmt и clippy по затронутым крейтам через cargo dacc run, не дольше 60 с; test <фильтр> — cargo dacc run nextest; gate — cargo dacc gate рабочего дерева; commit [--work <w-slug>] -F <файл> -- <пути> — cargo dacc commit, где --work дописывает трейлер Dacc-Work. Первая строка ответа — вердикт, последняя — LOG: <путь>, весь ответ не больше 8 КБ. Карточки ролей tools/agent/card-implementer.md, card-reviewer.md и card-scout.md, каждая не больше 1 КБ, говорят роли, чем она пользуется в dacc. AGENTS.md, порождаемый cargo dacc emit all, не содержит призывов без исполнителя (решение портфеля D-007.9): строки о навигации по реестру через find, grep и ls и о запуске cargo через tail и grep сняты в генераторе. Калитка, на которой стоят gate и commit, отвечает вердиктом и при малом буфере pipe: хэши файлов журнала не ждут чтения ответа git. Четыре работы: w-gate-hash-pipe (дефект), w-agents-md-calls, w-agent-commands, w-agent-cards."
    ),
    specification: crate::rfc::rfc_2026_004,
    max_radius: BlastRadius::Local,
);
