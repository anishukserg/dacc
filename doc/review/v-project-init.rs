use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-project-init",
    title: NonEmptyStr::new("Старт проекта: cargo dacc init и work new в форме фасада"),
    angle: NonEmptyStr::new("Прочитал init.rs, files.rs, checks.rs, work_new_form.rs, первую часть manifest.rs (распознавание форм и случай строки, добавленной человеком), разницу в скане (отсутствующие каталоги, rerun), README, DACC.md, решение 75 и запись upgrade; остальной manifest.rs, answer.rs и тесты читал по таблице порч, а не построчно. Сквозной тест сам не запускал, принял его по коду сценария и логу автора. Проверил в настоящих проектах: AGENTS.md в пилоте A нет, в пилоте B он порождён, build.rs пилота B собран из низкоуровневых функций. Прогоны и порчи делал автор, логи я читал дайджестом; после последней правки текста автор полный гейт не повторял, его проведёт посадка."),
    work: crate::work::w_project_init,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("1665fdceba4a7028d29d0c7598253c90078d87ef")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("Решение 75 расходилось с тем, что возможно: первая посадка без записи прав отказывает landing-denied, check_crate в новом реестре не собирается без dacc.rules, полный ярус требует rust-version и deny.toml. Нашёл автор."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Код пишет профиль a-owner и границу одобрения, вызова check_crate нет, ответ называет недостающее; решение 75 дополнено этими условиями и их ценой.") },
        },
        Finding {
            text: NonEmptyStr::new("Первый снимок писал dacc = \"<версия>\" с обычным требованием: собственный cargo update команды поднял бы закрепление до новейшего 1.x, и если инструмент не самый новый, status отказал бы tool-version-drift сразу после init, вопреки ограничению решения."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Версия точная в обоих разделах, тест это держит. Такую же защиту для внутренних зависимостей слоёв должна дать работа w-tool-tree-compat.") },
        },
        Finding {
            text: NonEmptyStr::new("Черновики записей кончались пустой секцией после ;, хотя это первое, что человек читает в реестре."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Черновики пишутся через запятую, тест это держит.") },
        },
        Finding {
            text: NonEmptyStr::new("Мой текст абзаца README был неверен в двух местах: одной записи invariant! мало для закрытия среза, а одной записи rule! мало для вызова check_crate. Автор проверил утверждения по коду, отказался писать их как есть и показал, что нужно на деле."),
            state: FindingState::Resolved { note: NonEmptyStr::new("README, DACC.md и решение 75 называют настоящие условия. Сами тексты тесты не держат, это остаётся границей.") },
        },
        Finding {
            text: NonEmptyStr::new("Сквозной тест идёт около 90 с в каждом прогоне nextest калитки: шаг тестов вырос с 86 до 114 с на занятой машине. Коммит только с записями реестра это не затрагивает."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято: это единственная проверка всего ритуала на реестре фасада. Цена названа владельцу.") },
        },
        Finding {
            text: NonEmptyStr::new("version::lock_version читает name и version из [[patch.unused]] как запись пакета. Нашёл автор, не чинил."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Вынесено в w-tool-tree-compat: эта работа и так меняет чтение версии.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 3),
);
