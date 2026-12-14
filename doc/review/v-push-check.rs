use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-push-check",
    title: NonEmptyStr::new("Второй круг по 08e18f7: восемь находок первого круга закрыты — хук судит подмножество диапазона push-check, журнал и имена судятся по всему диапазону, push по адресу настроенного удалённого, вердикт вершины, заголовок списка имён; правка внесла отказ push аннотированного тега и гонку заголовка вердиктов"),
    angle: NonEmptyStr::new("Сверка закрытия по git show 08e18f7 против 08e18f7^ (15 файлов), без полного ревью: .githooks/pre-push, hooks/pre_push.rs, push_check.rs, push_check/remote.rs, verdicts.rs, names.rs; тесты pre_push_ranges.rs, push_check_judges.rs, pre_push.rs, push_end_to_end.rs. Прогон пяти целей — TEST OK 26. Мутанты в рабочем дереве (возвращены): sh-хук без --remotes при известном rsha и Rust pushed_range с тем же — краснеет a_commit_of_another_remote_branch_needs_no_verdict_in_the_hook; push_check с коммитами-вердиктами после --not — краснеют оба теста push_check_judges о предке; хук с grep -cvFf — краснеет a_verdict_of_another_version_does_not_count. Пробы бинарём target/debug/cargo-dacc (свежее исходников) и хуком в /tmp с bare-удалённым: слияние ветки удалённого, push по адресу, push HEAD~1, аннотированный и лёгкий теги. Подмножество: lsha --not [rsha] --remotes=R ⊆ lsha --not --remotes=R для новой ссылки, известного и неизвестного rsha, адреса (R — найденное по url/pushurl) и тега (rev-list снимает тег). Логи push-check-r2-{1,2,hook}.log: 11 коммитов 17.7 с, повтор 0.16 с, хук 0.02-0.06 с. Отступление автора (tip-вердикт без Cargo.toml в вершине) принято: deny судить нечего, заметка печатается (deny.rs:20-23), без deny.toml при Cargo.toml — отказ. Не проверялось: cargo-deny по сети, хуки в проектах-потребителях, документы."),
    work: crate::work::w_push_check,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("08e18f720c92d184626b6a6d5bf87bd3d26e83ae")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[высокая] Хук требует вердикт коммита, которого push-check не судит. Хук при известной удалённой вершине берёт rsha..lsha (.githooks/pre-push:42-44, crates/dacc-cli/src/hooks/pre_push.rs:84-91), а push-check — tip --not --remotes=<remote> (crates/dacc-cli/src/push_check.rs:134-138). Коммит, который есть в другой ветке того же удалённого (слияние github/mutation-badge в master, push feature:main), хук считает уходящим, push-check исключает. Проба /tmp/rv-pc-a: side запушена без push-check, master = local + merge side; push-check origin — OK, 2 вердикта; git push origin master — «1 commit(s) without a push-check verdict»; повторный push-check — «all have verdicts», exit 0. Push невозможен без --no-verify. Исправить: один диапазон для обоих — хук берёт lsha --not rsha --remotes=<remote> (подмножество диапазона push-check), тест на слияние ветки удалённого через оба хука и сквозной push."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: хук берёт lsha --not rsha --remotes=<remote> (.githooks/pre-push:82-87, crates/dacc-cli/src/hooks/pre_push.rs:103-119) — подмножество tip --not --remotes=<remote> push-check (crates/dacc-cli/src/push_check.rs:138-142). Тест pre_push_ranges.rs::a_commit_of_another_remote_branch_needs_no_verdict_in_the_hook краснеет на мутанте и sh, и Rust. Проба: слияние ветки удалённого, push-check origin, git push origin master — exit 0."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[высокая] Вердикт без поиска имён и перепроверки журнала. crates/dacc-cli/src/push_check.rs:155-156 дописывает коммиты с вердиктом после --not: так из диапазона recheck_range (:174) и history_problems (:186) выпадают и все их предки, а свежий коммит-предок получает только проверку сообщения (:172) и вердикт (:208). Проба /tmp/rv-pc-c: удалённые priv и pub; коммит leak с внешним именем в файле лежит в priv (пришёл не через этот push-check), следующий коммит имя удаляет; push-check priv — вердикт next; push-check pub — «1 commit(s) checked», вердикт leak; git push pub master проходит хук, история с именем опубликована. Контроль: тот же push-check pub без файла вердиктов — REFUSED, commit leak contains an external name. Нарушено «Вердикты пишет только эта команда» в смысле честности вердикта и решение 9. Исправить: судить ровно fresh (диапазон base, а результат по коммитам fresh, или rev-list --no-walk по fresh), тест с двумя удалёнными."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: журнал и имена судятся по всему диапазону вершины (crates/dacc-cli/src/push_check.rs:175-196), сообщения — у каждого fresh (:174); вердикт пишется только без проблем (:204-221). Тесты push_check_judges.rs::an_ancestor_with_an_external_name_is_judged_though_a_descendant_has_a_verdict и a_forged_landing_in_an_ancestor_is_rechecked_though_a_descendant_has_a_verdict краснеют на мутанте с коммитами-вердиктами после --not."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Push по URL на новую ссылку не проходит никогда. При git push <url> первый аргумент хука — URL, и --remotes=<url> (.githooks/pre-push:46, crates/dacc-cli/src/hooks/pre_push.rs:92-96) не совпадает ни с одной ссылкой: хук требует вердикты всей истории, а push-check URL не принимает (crates/dacc-cli/src/push_check.rs:67-75) и коммиты веток удалённого не судит. Проба /tmp/rv-pc-a: git push /tmp/rv-pc-a/remote.git fresh — «1 commit(s) without a push-check verdict», git push origin fresh того же коммита — проходит. Прежний хук судил всю историю и пропускал. Исправить: имя, которого нет среди удалённых, — --remotes без имени или удалённый по URL из настройки; тест на push по URL."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: адрес приводится к настроенному удалённому по url/pushurl (crates/dacc-cli/src/push_check/remote.rs:21-41, .githooks/pre-push:25-48), push-check принимает адрес (push_check.rs:73-79); адрес без удалённого — отказ одной строкой. Тест pre_push_ranges.rs::a_push_by_address_is_judged_as_a_push_to_its_remote; проба git push <путь bare> fresh — exit 0."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[средняя] cargo-deny больше не судит каждую отправляемую вершину. crates/dacc-cli/src/push_check.rs:188 зовёт deny только для вершины push-check, а вердикт получают все коммиты диапазона; хук не отличает вердикт вершины от вердикта промежуточного коммита. Сценарий: A вносит уязвимую зависимость, B её чинит, push-check на B, затем git push github HEAD~1:master (или тег на A) — публикуется вершина A, чьё дерево cargo-deny не видел; прежний хук гонял deny на каждом lsha (aad6b83^:crates/dacc-cli/src/hooks/pre_push.rs:59). Исправить: помечать вердикт вершины (строка с признаком deny) и требовать его у lsha в обоих хуках, либо записать потерю ограничением в решении 83; тест на push промежуточного коммита."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: вердикт вершины <sha> <версия> tip пишется только после cargo-deny по её дереву (crates/dacc-cli/src/push_check.rs:198-221), хук требует его у каждого lsha (.githooks/pre-push:95-96, hooks/pre_push.rs:67). Тест pre_push_ranges.rs::every_pushed_tip_needs_its_own_tip_verdict; проба push HEAD~1 после push-check по HEAD — отказ с подсказкой --tip. Аннотированный тег этим путём не проходит — отдельная находка ниже."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Вердикт пишется, когда внешние имена не искались: пустой или отсутствующий список — только заметка (crates/dacc-cli/src/push_check.rs:180-184), затем запись вердиктов (:208). Список, заведённый позже, этих коммитов уже не судит: вердикт той же версии засчитан. Прежний хук искал имена при каждом push, как только список появлялся. Исправить: без списка не писать вердикты (или писать с отметкой списка, которую хук не засчитывает), тест."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: заголовок # names <хэш списка> (crates/dacc-cli/src/push_check/verdicts.rs:33-64, .githooks/pre-push:49-62): вердикты при пустом списке недействительны, как только список задан или изменён; push-check начинает файл заново. Тест pre_push_ranges.rs::a_change_of_the_external_name_list_voids_the_verdicts."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Первая строка ответа — не вердикт: заметки идут в stderr до строки вердикта в stdout (crates/dacc-cli/src/push_check.rs:194-196 перед :203/:214; crates/dacc-cli/src/push_check/names.rs:205-208). В логе автора push-check-measure.log первой идёт «push-check: external names: 10 commit(s) after the history boundary», в пробах — «no Cargo.toml … dependencies were not checked». Тест читает только stdout (crates/dacc-cli/tests/push_check.rs:35-37). Исправить: заметки после строки вердикта, тест по объединённому выводу."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: заметки собираются и печатаются после строки вердикта (crates/dacc-cli/src/push_check.rs:210-211, :227-234, names.rs:206); в push_check/*.rs других eprint нет. Тест push_check_judges.rs::the_first_line_of_the_merged_output_is_the_verdict читает объединённый вывод 2>&1."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Подсказка хука «run: cargo dacc push-check» (.githooks/pre-push:58, crates/dacc-cli/src/hooks/pre_push.rs:59) не называет ни удалённый, ни вершину: при push ветки, которая не HEAD, или в удалённый, не являющийся upstream, названная команда судит другой диапазон (HEAD, upstream) и отказ повторяется. Исправить: подсказка cargo dacc push-check <remote> --tip <локальная ссылка>."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: подсказка называет cargo dacc push-check <remote> --tip <ссылка или sha> для каждой ссылки (.githooks/pre-push:98-102, hooks/pre_push.rs:71-80). Тесты pre_push_ranges.rs (every_pushed_tip_…, a_change_of_the_external_name_list_…) проверяют текст."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Тест «префикс версии вердиктом не служит» (crates/dacc-cli/tests/pre_push.rs:119-123) берёт запись длиннее текущей версии ({VERSION}0), а опасна запись-префикс. Проба: мутант .githooks/pre-push с grep -cvFf вместо grep -cvxFf пропускает вердикты «<sha> 1.1» при версии 1.1.0 (exit 0), а на 0.0.1 и 1.1.00 отказывает — тест остаётся зелёным. Исправить: добавить запись с версией-префиксом текущей."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("08e18f7: случай префикса версии добавлен (crates/dacc-cli/tests/pre_push.rs:94-99). Мутант .githooks/pre-push:94 с grep -cvFf — тест a_verdict_of_another_version_does_not_count краснеет («префикс версии, sh»)."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Аннотированный тег не уходит никогда. Для тега git отдаёт хуку sha объекта тега, хук ищет вердикт вершины по нему (.githooks/pre-push:96, crates/dacc-cli/src/hooks/pre_push.rs:67), а push-check пишет вершину по rev-parse <tip>^{commit} — sha коммита (crates/dacc-cli/src/push_check.rs:123-125, :216-221). Проба в /tmp: push-check origin --tip refs/tags/v1 — «0 commit(s) to push, all have verdicts», git push origin v1 — «tip without a tip verdict — run: cargo dacc push-check origin --tip refs/tags/v1», тот же отказ у cargo dacc hook pre-push; подсказка зацикливается, остаётся только --no-verify. Лёгкий тег уходит. До 08e18f7 вершина не требовалась, тег уходил. Исправить: хук сравнивает вершину по lsha^{commit} (sh: git rev-parse; Rust: так же), тест на push аннотированного тега через оба хука."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Заголовок файла вердиктов считается при записи, а имена читаются в начале суда: crates/dacc-cli/src/push_check.rs:185-186 читает список, verdicts.rs:97 и :113 (names_header) хэшируют его заново при записи после журнала, имён и cargo-deny (секунды–десятки секунд, лог r2-1 — 17.7 с). Сменился список за это время — вердикты, данные по старому списку, ложатся под хэш нового, и хук их засчитывает. Исправить: хэш списка взять один раз до чтения имён и передать в record; при расхождении — не писать."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 14),
);
