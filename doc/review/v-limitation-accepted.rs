use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-limitation-accepted",
    title: NonEmptyStr::new("Принятое ограничение: сверка при сборке, status и ls"),
    angle: NonEmptyStr::new("Прочитал сверку в consistency.rs, порождение в plan.rs и lib.rs, чтение причины в access/limitation.rs и абзац DACC.md; тесты читал по таблице порч, а не построчно. Настоящий текст ошибки сборки видел в отчёте автора, прогоны и порчи делал автор, логи я читал дайджестом. На настоящем проекте принятое ограничение не применялось."),
    work: crate::work::w_limitation_accepted,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("82215d8179b6ffe44fb76103a58e4ac0994d2bab")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("В первом снимке снятая работа Divergence всё ещё запрещала принять ограничение, а файл снятой работы удалить нельзя, потому что на него ссылается журнал: путь «решили не чинить, сняли заглушку, приняли» был невозможен. Нашёл автор и закрепил тестом, решение оставил ревьюеру."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Сверка смотрит на WORK_STATES: снятая работа ничего не держит, живая держит. Тест перевёрнут и идёт настоящей сборкой в обеих формах.") },
        },
        Finding {
            text: NonEmptyStr::new("Общее утверждение не называло запись: в реестре на сотню ограничений виновника пришлось бы искать вручную."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Утверждение порождается на каждую запись и называет slug ограничения, как соседние проверки работ.") },
        },
        Finding {
            text: NonEmptyStr::new("build.rs, собранный из отдельных функций скана, новой сверки не получает: она порождается только в emit_registry, потому что требует WORK_STATES. Такой проект может иметь причину вместе с живой работой, и сборка этого не заметит."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято и названо в комментарии функции: пилот B, единственный такой проект, при переводе переходит на emit_registry. Сам такой build.rs автор не собирал.") },
        },
        Finding {
            text: NonEmptyStr::new("Причина по смыслу не проверяется: принять можно что угодно."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Граница названа в DACC.md и в решении 77; status и ls держат принятое на виду.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 3),
);
