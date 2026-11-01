use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-digest-nextest",
    title: NonEmptyStr::new("Независимое ревью чтения short-формата и nextest и глагола nextest раннера"),
    angle: NonEmptyStr::new(
        "Снимок fd0fb1a. Чтение разбора digest_nextest.rs и short_head, изменённых старых тестов; собственный скрипт сверки по всем 200 журналам AngaraBase; пробы бинарником на своём крейте с упавшим тестом, сегфолтом и пропущенным тестом; порченые журналы; настоящий прогон раннера на копии дерева AngaraBase с его профилем quiet; весь список отказываемых аргументов. Порчи автора и полный прогон workspace ревьюер не повторял."
    ),
    work: crate::work::w_digest_nextest,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("fd0fb1a9880528c624a32ecbee335715a1375ef4")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Настоящие журналы AngaraBase: нет ли ложных зелёных и совпадают ли имена."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Свой скрипт по 200 журналам. Ложных зелёных ноль: первая версия скрипта подняла 14, все ошибка моей регулярки (0 failed), исправленная подняла 3, это тест с именем failed_statement_inside_savepoint в зелёных прогонах на 4925 и 5003 теста. Имена упавших nextest по grep и по digest совпали во всех журналах, счёт прошедших совпал со строкой Summary. Настоящий упавший журнал на 3686 байт дал два теста с местом и утверждением; зелёные на мегабайты дают несколько строк."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Формы вывода nextest на настоящем упавшем крейте и при изменённом выводе: упасть в провал, а не в зелёный."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Пробы: профиль по умолчанию и quiet, --failure-output never (имя без места), --status-level none с --final-status-level none (провал без имени по Summary), --color always, --no-capture (имя без места, граница названа), --retries 1, --no-run (no test ran), фильтр без совпадений (код 4, причина показана последними строками) и --no-tests pass (no test ran, OK). SIGSEGV назван сигналом. Журнал со снятыми отступами: строка состояния не узнана, но Summary даёт два провала без имени и выход 1. Журнал, обрезанный до Summary: ошибка и провалы, выход 1. Разбор устроен в безопасную сторону: незнакомое слово с номером считается провалом, а Summary сверяет число."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Глагол nextest: что отказывает и работает ли на настоящем проекте."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Все 14 аргументов до -- отказывают кодом: --config-file, --tool-config-file, --archive-file, --binaries-metadata, --cargo-metadata, --debugger, --tracer, обе формы --cargo-message-format, --message-format, --config, -Z, --fix, --open. Слова list и archive становятся фильтром теста, а не подкомандой: cargo nextest run list даёт код 4, другие подкоманды недоступны. Без cargo-nextest отказ run-nextest-missing. Копия дерева AngaraBase, --offline --profile quiet -p engine-utils: passed 256, ignored 2, RUN OK за 63 с вместе со сборкой, журнал 67 КБ лёг в .cargo-target/dacc-run, то есть build.target-dir проекта уважен."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Журнал без тестов о тестах молчит; изменённые старые тесты не ослаблены."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Правки в digest_command.rs и gate_diag.rs усиливают проверку: требуют DIGEST OK (no errors) и отсутствия passed 0. В digest_logs.rs проверка вердикта заменена проверкой числа строк, потому что вердикта о тестах больше нет. Поля JSON прежние, как требует решение 71; смена текста названа в upgrade."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Размер ответа на журналах с ошибками: на 65 журналах 2,64 МБ журнала дают 2,56 МБ ответа, у 10% журналов ответ больше 52 КБ, максимум 106 КБ."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Не дефект этой работы: контракт решения 71 велит назвать каждое различное сообщение, и журнал больше ответа не становится. Но для цели проекта это главное слабое место раннера: агент, раньше резавший вывод head, получит 100 КБ в контекст. В журнале на 583 ошибки различных пар код и текст всего 79, а кодов 11, так что место в ключе свёртки завышает различие. Передано в w-access-budgets: свёртка по коду и тексту с числом и первым местом и потолок ответа. Эта работа должна идти раньше, чем раннер предложат AngaraBase."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Слово ignored в тексте для nextest: на журнале с фильтром печатается ignored 740, хотя это пропущенные фильтром."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Низкая важность, поле JSON по решению 71 менять нельзя, а текст слово в слово читается верно только для libtest. Передано в w-access-budgets, которая и так меняет печать digest: в тексте писать skipped для пропущенных nextest."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Журнал обычной сборки, оборванный на Compiling без Finished и без ошибки, читается как DIGEST OK (no errors)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Один такой журнал из 200. Утверждение верно буквально: ошибок в журнале нет. Без кода выхода оборванную сборку не отличить от идущей; граница названа в upgrade, а раннер решает по коду cargo. Принято как граница."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
