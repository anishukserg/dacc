use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-ci-removal",
    title: NonEmptyStr::new("Первый круг по a86367c: workflow сняты чисто, ci_policy для pages.yml не ослаблен, red_before читаются, CHANGELOG по формату 1.1.0; но тексты обещают проверки без вызывающего — push-check в раннере пуст, ночного яруса нет, независимость от калитки дерева потеряна без записи"),
    angle: NonEmptyStr::new("git diff e08def9 a86367c целиком (25 файлов) против outcome w-ci-removal в редакции e08def9, решения 83 и decisions.md дирижёра; сверка с кодом push_check.rs, push_check/deny.rs, .githooks/pre-push, .githooks/pre-commit, message.rs, tools/release/check (HEADER, раздел unreleased — тот же путь, что у 1.1.0 в 815bec4). Проба: свежий git clone дерева — git rev-list HEAD --not --remotes=origin пуст (0 коммитов). Правка outcome автором допустима: решение 5 дирижёра её разрешает, критерий не ослаблен — уточнено лишь, что l-ci-self-judging закрыто раньше. Оставшиеся CI (GUARANTEES:41,43, CONTRIBUTING:27, GUIDE:422,424, digest и CI-лог) — согласен. Имена тестов из red_before журнала (:2519, :3071) сохранены, смысл тот же. Не проверялось: прогоны тестов и калитки, настройки GitHub, cargo dacc rules и emit --check (их держит гейт коммита)."),
    work: crate::work::w_ci_removal,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("a86367c5c71eca2a74d4b08225706e23b0a8fa04")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[высокая] Рекомендованная серверная проверка пуста. doc/limitation/l-no-server-check.rs:10, GUARANTEES.md:233, CHANGELOG.md:7-8 и doc/upgrade/GUIDE.md:424-425 советуют запускать cargo dacc push-check в своём раннере как серверную проверку. Но диапазон push-check — <tip> --not --remotes=<remote> (crates/dacc-cli/src/push_check.rs:141-145): в раннере после push вершина уже в refs/remotes/origin, диапазон пуст, сообщения, журнал и имена не судятся (:164, :176), проходит только cargo-deny вершины. Проба: свежий клон — rev-list HEAD --not --remotes=origin = 0. Сценарий: проект по совету ставит раннер, тот зелёный на коммите с --no-verify и ручным приземлением — ровно тот красный-никто-не-смотрит наоборот, от которого уходит решение 83. Исправить: в раннере называть то, что судит пришедший диапазон (cargo dacc msg-check --range <before>..<after>, gate --journal-only --base --at, gate --full), либо дать push-check режим --base."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Ночной ярус описан как существующий. GUARANTEES.md:193 (точки уровня hook + gate) и :233 (пять точек, the nightly tier (coverage, mutations)), CHANGELOG.md:5-6 называют ночной ярус точкой проверки; в дереве его нет — в crates/dacc-cli/src/gate* нет ни флага, ни шага, работа w-nightly-quality в статусе planned (doc/work/w-nightly-quality.rs). С этой работы покрытие и мутации не считаются нигде. Это то обещание проверки без вызывающего, которое решение 83 запрещает. Исправить: назвать ярус будущим (после w-nightly-quality) или до её приземления снять из списка точек; в GUARANTEES — честно: покрытие и мутации сейчас не меряются."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Независимость от калитки проверяемого дерева потеряна без записи. Снятый шаг gate.yml «cargo test --workspace до калитки» и снятая ветка теста ci_policy (была в ci_workflows_neither_trust_nor_silence_themselves) были исполнителем l-ci-self-judging (Resolved(w_ci_hardening)). Теперь каждая точка зовёт калитку из того же дерева: .githooks/pre-commit:6 — cargo run -p dacc-cli, cargo dacc — алиас на сборку дерева; правка калитки, которая пропускает шаг, судится ею же. Ни l-no-server-check, ни «Седьмое» решения 83, ни GUARANTEES это не называют, а l-ci-self-judging остаётся Resolved с исполнителем, которого нет. Исправить: записать остаточный риск (в l-no-server-check или отдельным ограничением) и сказать в 83, что часть решения 18 о независимости снята."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] CONTRIBUTING.md:39-42 утверждает настройки GitHub, которых никто не проверил, и не говорит снять старую. Решение владельца (decisions.md п.4) о force-push и up-to-date молчит; «branches must be up to date» на GitHub — подопция Require status checks, без обязательной проверки её не настроить. Прежний текст велел сопровождающему включить обязательную проверку gate; новый не велит её снять. Сценарий: если правило стоит, коммиты без статуса gate (workflow снят) ждут его вечно, PR не сливается, прямой push при enforce admins отказан. Исправить: убрать утверждение о правилах или сверить с настройками; добавить шаг «снять required status check gate»."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] doc/upgrade/GUIDE.md:420 и :424-425 искажают руководство перехода на 1.1.0. Строка 420 о пилоте B («гейт идёт при посадке и в push-check, там пилот B сегодня») — неверна: у пилота B свой CI (раздел 6 описывает его задание), push-check калитку не запускает (push_check.rs:176-206), а в 1.1.0 команды push-check нет (crates/dacc-cli/src/push_check.rs отсутствует в 815bec4). Проект на 1.1.0 по разделу 6 зовёт несуществующую команду. Исправить: вернуть строке 420 смысл «при посадке и в CI пилота B», раздел 6 пометить как совет для 1.2+ или не трогать до руководства 1.2."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] crates/dacc-cli/src/message.rs:15-18: «так проверяется путь в основную ветку… правку на сайте, коммит без хуков, слияние кнопкой». У msg-check --range вызывающего больше нет (только тесты), а правка на сайте и слияние кнопкой не проходят через локальный push-check — их не судит ничто. Комментарий обещает проверку без исполнителя; l-no-server-check называет лишь --no-verify, правки на GitHub не названы. Исправить: комментарий — команда для своего раннера; в ограничение добавить правки и слияния на стороне GitHub."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] SECURITY.md:27-28 «against a fresh advisory database, by push-check before every push». cargo-deny идёт только для вершины без вердикта вершины текущей версии (crates/dacc-cli/src/push_check.rs:160, :201); повторный push той же вершины (тег на старый коммит, push в другой remote с тем же файлом вердиктов) идёт по вердикту, выданному по базе дня первого суда. Исправить: «before the first push of each tip»."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] crates/dacc-cli/tests/ci_policy.rs:16 берёт только *.yml, а новый тест only_the_site_delivery_workflow_remains (:88-96) держит правило «проверки не живут в workflow». Файл .github/workflows/ci.yaml GitHub исполнит, а тест и политика закрепления его не видят. Исправить: брать yml и yaml."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 14),
);
