use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-push-check",
    title: NonEmptyStr::new("Первый круг по aad6b83: диапазоны push-check и хука расходятся — push коммитов с другой ветки удалённого и push по URL нельзя пройти без --no-verify, а коммит-предок уже проверенного получает вердикт без поиска имён и перепроверки журнала; cargo-deny больше не судит каждую отправляемую вершину"),
    angle: NonEmptyStr::new("Полное ревью git show aad6b83 против aad6b83^ (33 файла) против outcome w-push-check и решения 83 («Второе», «Третье»); прежние гарантии — aad6b83^:crates/dacc-cli/src/hooks/pre_push.rs, pre_push_names.rs, .githooks/pre-push. Сверены по коду диапазоны push_check.rs:134-156 против .githooks/pre-push:42-47 и hooks/pre_push.rs:78-97, запись вердиктов verdicts.rs, deny.rs, names.rs (дифф переименования), тесты pre_push.rs, push_check.rs, push_end_to_end.rs. Доказательства автора прочитаны: push-check-measure.log (10 коммитов, 8.3 с), push-check-hook-time.log (0.019 с), push-check-test.log (TEST OK 2918), push-check-commit.log (GATE OK 16 of 16). Пробы бинарём target/debug/cargo-dacc и хуком .githooks/pre-push в /tmp: rv-pc-a (слияние ветки удалённого, push по URL), rv-pc-c (два удалённых, коммит с внешним именем, удалённым в следующем); мутант хука без -x у grep против вердикта версии-префикса. Код не менялся. Не проверялось: полный прогон, cargo-deny по сети, установка хуков в проектах-потребителях, документы."),
    work: crate::work::w_push_check,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("aad6b830decc874adb4f6fba7a7a4aef6ab1cb76")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[высокая] Хук требует вердикт коммита, которого push-check не судит. Хук при известной удалённой вершине берёт rsha..lsha (.githooks/pre-push:42-44, crates/dacc-cli/src/hooks/pre_push.rs:84-91), а push-check — tip --not --remotes=<remote> (crates/dacc-cli/src/push_check.rs:134-138). Коммит, который есть в другой ветке того же удалённого (слияние github/mutation-badge в master, push feature:main), хук считает уходящим, push-check исключает. Проба /tmp/rv-pc-a: side запушена без push-check, master = local + merge side; push-check origin — OK, 2 вердикта; git push origin master — «1 commit(s) without a push-check verdict»; повторный push-check — «all have verdicts», exit 0. Push невозможен без --no-verify. Исправить: один диапазон для обоих — хук берёт lsha --not rsha --remotes=<remote> (подмножество диапазона push-check), тест на слияние ветки удалённого через оба хука и сквозной push."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[высокая] Вердикт без поиска имён и перепроверки журнала. crates/dacc-cli/src/push_check.rs:155-156 дописывает коммиты с вердиктом после --not: так из диапазона recheck_range (:174) и history_problems (:186) выпадают и все их предки, а свежий коммит-предок получает только проверку сообщения (:172) и вердикт (:208). Проба /tmp/rv-pc-c: удалённые priv и pub; коммит leak с внешним именем в файле лежит в priv (пришёл не через этот push-check), следующий коммит имя удаляет; push-check priv — вердикт next; push-check pub — «1 commit(s) checked», вердикт leak; git push pub master проходит хук, история с именем опубликована. Контроль: тот же push-check pub без файла вердиктов — REFUSED, commit leak contains an external name. Нарушено «Вердикты пишет только эта команда» в смысле честности вердикта и решение 9. Исправить: судить ровно fresh (диапазон base, а результат по коммитам fresh, или rev-list --no-walk по fresh), тест с двумя удалёнными."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Push по URL на новую ссылку не проходит никогда. При git push <url> первый аргумент хука — URL, и --remotes=<url> (.githooks/pre-push:46, crates/dacc-cli/src/hooks/pre_push.rs:92-96) не совпадает ни с одной ссылкой: хук требует вердикты всей истории, а push-check URL не принимает (crates/dacc-cli/src/push_check.rs:67-75) и коммиты веток удалённого не судит. Проба /tmp/rv-pc-a: git push /tmp/rv-pc-a/remote.git fresh — «1 commit(s) without a push-check verdict», git push origin fresh того же коммита — проходит. Прежний хук судил всю историю и пропускал. Исправить: имя, которого нет среди удалённых, — --remotes без имени или удалённый по URL из настройки; тест на push по URL."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] cargo-deny больше не судит каждую отправляемую вершину. crates/dacc-cli/src/push_check.rs:188 зовёт deny только для вершины push-check, а вердикт получают все коммиты диапазона; хук не отличает вердикт вершины от вердикта промежуточного коммита. Сценарий: A вносит уязвимую зависимость, B её чинит, push-check на B, затем git push github HEAD~1:master (или тег на A) — публикуется вершина A, чьё дерево cargo-deny не видел; прежний хук гонял deny на каждом lsha (aad6b83^:crates/dacc-cli/src/hooks/pre_push.rs:59). Исправить: помечать вердикт вершины (строка с признаком deny) и требовать его у lsha в обоих хуках, либо записать потерю ограничением в решении 83; тест на push промежуточного коммита."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Вердикт пишется, когда внешние имена не искались: пустой или отсутствующий список — только заметка (crates/dacc-cli/src/push_check.rs:180-184), затем запись вердиктов (:208). Список, заведённый позже, этих коммитов уже не судит: вердикт той же версии засчитан. Прежний хук искал имена при каждом push, как только список появлялся. Исправить: без списка не писать вердикты (или писать с отметкой списка, которую хук не засчитывает), тест."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Первая строка ответа — не вердикт: заметки идут в stderr до строки вердикта в stdout (crates/dacc-cli/src/push_check.rs:194-196 перед :203/:214; crates/dacc-cli/src/push_check/names.rs:205-208). В логе автора push-check-measure.log первой идёт «push-check: external names: 10 commit(s) after the history boundary», в пробах — «no Cargo.toml … dependencies were not checked». Тест читает только stdout (crates/dacc-cli/tests/push_check.rs:35-37). Исправить: заметки после строки вердикта, тест по объединённому выводу."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Подсказка хука «run: cargo dacc push-check» (.githooks/pre-push:58, crates/dacc-cli/src/hooks/pre_push.rs:59) не называет ни удалённый, ни вершину: при push ветки, которая не HEAD, или в удалённый, не являющийся upstream, названная команда судит другой диапазон (HEAD, upstream) и отказ повторяется. Исправить: подсказка cargo dacc push-check <remote> --tip <локальная ссылка>."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Тест «префикс версии вердиктом не служит» (crates/dacc-cli/tests/pre_push.rs:119-123) берёт запись длиннее текущей версии ({VERSION}0), а опасна запись-префикс. Проба: мутант .githooks/pre-push с grep -cvFf вместо grep -cvxFf пропускает вердикты «<sha> 1.1» при версии 1.1.0 (exit 0), а на 0.0.1 и 1.1.00 отказывает — тест остаётся зелёным. Исправить: добавить запись с версией-префиксом текущей."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 14),
);
