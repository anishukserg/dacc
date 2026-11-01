use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-dacc-run",
    title: NonEmptyStr::new("Независимое ревью раннера cargo dacc run"),
    angle: NonEmptyStr::new(
        "Два круга: снимок 0c201fb (пять находок) и снимок 3b14f32 (все закрыты). Чтение всего диффа и пробы собранным бинарником на своих крейтах и в самом дереве DACC: успех и провал test, clippy с -- -D warnings, check, doc, --no-run, -- --list, фильтр без совпадений, сокращения флагов cargo, неустановленный тулчейн, каталог без cargo, прогон, убитый по таймауту, clippy --fix, повторная сборка через алиас, ошибка компиляции в зависимости инструмента. Порчи и полный прогон workspace выполнял автор; порчи ревьюер не повторял."
    ),
    work: crate::work::w_dacc_run,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("3b14f32ee090207a12e1be5b6b012fd0653a6854")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Путь журнала был неизвестен до конца прогона. Проба: тест со сном 25 с, timeout 4 cargo-dacc dacc run test: код 124, вывод пуст, журнал лежит в dacc-run, но имени агент не знает и запускает заново. Раннер должен был избавить именно от этого."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На снимке 3b14f32 та же проба даёт первой строкой log: <путь>, файл существует и содержит вывод. С --format json строка идёт на stderr, stdout остаётся пуст до исхода. Файл создаётся с create_new до запуска cargo (run_log.rs), announce сбрасывает буфер (run.rs). Живой таймаут клиента не проверялся, только timeout и поддельный cargo."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "cargo dacc run clippy --fix --allow-dirty переписал src/lib.rs и ответил RUN OK. В рабочем пространстве DACC это запись и в крейт реестра, а команда обещает, что в реестр не пишет. doc --open запускает браузер."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На снимке 3b14f32 оба отказывают кодом run-arg-refused, выход 2, git status дерева чист. После -- аргументы по-прежнему не проверяются. Граница названа в upgrade: разрешение по префиксу не сильнее cargo test, прогон исполняет код дерева."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Пустая проверка выглядела зелёной: run test --no-run и run test -- --list печатали passed 0, ignored 0 и RUN OK."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На снимке 3b14f32 --no-run и фильтр без совпадений печатают no test ran и RUN OK, обычный прогон — passed 1, ignored 1. Код выхода по-прежнему решает cargo. data.tests_ran есть только у глагола test, у check его нет. Поведение команды digest и отказа шага калитки не изменилось: Counts::Always (digest.rs)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "В дереве DACC алиас сперва собирает инструмент. Проба: синтаксическая ошибка в crates/dacc-rules/src/live.rs, cargo dacc run check -p dacc-rules: сырой вывод rustc, код 101, журнала и digest нет."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Это граница дерева DACC, у продукта бинарник уже установлен; кодом её не обойти. На снимке 3b14f32 граница названа в README и upgrade."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "AGENTS.md и README говорили The exit code is cargo's: 0, 1, 2. Cargo даёт 101, раннер возвращает 1."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На снимке 3b14f32 текст говорит, что код выхода решает cargo: 0 при успехе, 1 при провале, 2 при отказе. Правка в генераторе emit.rs, AGENTS.md порождён."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Запуск: глагол, закрытый список, вставка JSON до аргументов пользователя, отказы аргументов."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Подтверждено пробами. clippy -- -D warnings доходит до clippy. --config, -Z, -Zhelp, --message-format отказывают кодом. Cargo не принимает сокращений: --conf, --confi, --message-form и --messag-format дают его отказ с причиной, код 1, значит обхода списка ими нет. Неустановленный тулчейн 9.9.9: отказ run-no-cargo-tree с причиной cargo, без установки, число тулчейнов не изменилось. Каталог без Cargo.toml: выход 2. Аргумент, которого cargo не знает: причина показана последними строками журнала, код 1."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Настоящее дерево DACC: упавший тест, успех, повторная сборка через алиас."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Порча в live.rs: failed live::tests::a_member_the_rule_does_not_reach_counts_zero_everywhere at crates/dacc-rules/src/live.rs:126:9 со значениями, passed 160, RUN FAILED test (cargo code 101), выход 1. Успех: passed 320. После cargo check тот же check через cargo dacc run: fresh, и прямой cargo check после него тоже не пересобирает; окружение алиаса фингерпринт не сбивает. Файл восстановлен, blob сверен со снимком."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Изменение format::scan, peek_format и install_failure_report: разбор --format кончается на первом --."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Затрагивает и commit, work, review snapshot: --format json после -- теперь не значит машинный ответ. Там это и так путь, а не флаг, поэтому поправка верна; упомянуть в upgrade не требуется, форма команд в help не менялась."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Граница для главного потребителя: раннер не знает nextest и short-формата."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "В AngaraBase 703 из 927 запусков cargo идут через nextest, cargo test — 9 раз, поэтому эта работа там почти ничего не даёт без w-digest-nextest. Upgrade называет границу. Не дефект работы, а порядок плана: следующая работа и есть эта."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 1),
);
