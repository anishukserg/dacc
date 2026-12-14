use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-extra-steps",
    title: NonEmptyStr::new("Первый круг по fbf135a: добавочные шаги калитки по ярусам commit, land и nightly в целом выполняют исход, строка вердикта и JSON без шагов прежние, ручки ослабления видят переименование, удаление и непрочитанного родителя; три находки средние — закреплённая версия сверяется префиксом без границы, обрезка вывода срезает первую строку-вердикт шага, прерванная калитка оставляет шаг сиротой; четыре низкие"),
    angle: NonEmptyStr::new("git show fbf135a против fbf135a^ (16 файлов) против исхода doc/work/w-gate-extra-steps.rs и «Первое» doc/adr/adr-2026-082.rs:26-31, потребитель doc/work/w-nightly-quality.rs, досье /tmp/dacc-agent/1.2/dossier-gate-extra-steps.md:66. Читаны config/extra.rs, config.rs (разбор), gate/extra.rs, gate/timed.rs, gate/sequence.rs (ранние выходы до extra_run), gate/args.rs, gate/verdict.rs, loosening/extra_steps.rs и knobs_in (loosening.rs:250-270), тесты обоих файлов. Порча с возвратом: сигнал ведущему вместо группы (timed.rs:88, `-{}` → `{}`) — тест a_timed_out_step_fails_and_its_grandchildren_are_killed красный (внук пережил тайм-аут), код возвращён. Полный прогон калитки и прочие тесты не запускались; поведение nextest с группами процессов на тест — по документации, не пробой."),
    work: crate::work::w_gate_extra_steps,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("fbf135acf47d4252d770a38e3ef967972f3616c7")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[средняя] Закреплённая версия сверяется голым префиксом. crates/dacc-cli/src/gate/extra.rs:52-53 — text.trim_start().starts_with(pin): закрепление step_x_version = \"cargo-dupes 0.2.1\" (ADR-2026-082 «Третье» закрепляет ровно 0.2.1) принимает cargo-dupes 0.2.10 и 0.2.19, \"rustqual 1.8\" — rustqual 1.80.0. Закреплённая версия перестаёт быть закреплённой без ручки и без отказа. Исправить: после префикса — конец строки или символ не из [0-9A-Za-z.] (граница компонента версии); тест a_wrong_tool_version_refuses_before_the_step_runs дополнить случаем «faketool 1.2» против «faketool 1.20.0»."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Обрезка до 8 КБ срезает первую строку вывода шага — его вердикт. ADR-2026-082:26-28: «первая строка вывода шага — вердикт»; досье :66 и w-nightly-quality: числа покрытия и мутантов идут в первую строку шага. crates/dacc-cli/src/gate/extra.rs:139-165 (render) оставляет хвост, start = text.len() - room (:151): у cargo mutants и llvm-cov с выводом больше 8 КБ строка-вердикт шага уходит, а строка калитки (extra step cov: ok in N s, :86-90) чисел не несёт, вердикт ночного прогона (verdict.rs, nightly) — тоже. Исправить: сохранять первую строку шага и хвост, резать середину; тест a_long_step_output_is_cut_to_eight_kilobytes — со строкой-вердиктом в начале вывода."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Прерванная калитка оставляет шаг сиротой. crates/dacc-cli/src/gate/timed.rs:46 — process_group(0) выводит шаг из группы переднего плана: Ctrl-C в терминале, SIGTERM/SIGKILL группе калитки от раннера или тайм-аута инструмента агента получает только dacc; цикл :56-70 убит, terminate (:75) не вызывается, и cargo mutants / llvm-cov продолжает часами писать в target/gate-*/ рядом со следующим прогоном (замок build_lock по pid — lock.rs:106-110 — считает мёртвую калитку ушедшей). Тайм-аут шага это не покрывает. Исправить: при сигнале калитки убивать группу шага (обработчик SIGINT/SIGTERM без новых зависимостей — через уже используемые средства, либо PR_SET_PDEATHSIG ведущему) или записать ограничение; тест: убить калитку во время шага и проверить, что группа шага мертва."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] «Убивается вся группа» верно лишь для потомков, оставшихся в группе. crates/dacc-cli/src/gate/timed.rs:21 (GRACE 2 с), :75-83: потомок с собственной группой или сессией (setsid; cargo-nextest — первый потребитель через llvm-cov nextest и mutants --test-tool nextest — по своей документации ставит каждый тест в свою группу и сам добивает их после своей отсрочки, по умолчанию дольше 2 с) переживает KILL, посланный nextest раньше, чем тот убрал тесты. Исправить: отсрочку дольше отсрочки nextest или назвать предел в README и gate.rs:127."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Команда делится по пробелам без кавычек и без отказа. crates/dacc-cli/src/config/extra.rs:123 → config/values.rs:59 (split_whitespace): step_x_command = \"sh -c 'cargo a && cargo b'\" молча становится аргументами sh, -c, 'cargo, a, &&, … и падает непонятно. Так же у gate_command, но там это прежнее; для новых ключей отказ на кавычке в значении с подсказкой «команда без оболочки — вынесите в скрипт» дешевле."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Защита видит слова команды, а не то, что она запускает. crates/dacc-cli/src/loosening/extra_steps.rs:28 сравнивает Vec слов: шаг step_x_command = \"sh tools/check.sh\" ослабляется правкой tools/check.sh (exit 0) без Dacc-Loosen; так же настройки инструмента (.cargo/mutants.toml, alias в .cargo/config.toml). Вне буквы исхода («ключи шагов защищены»), но обходит его смысл; назвать в README/ограничении или отнести к w-rules-protection. Там же: ADR-2026-082 «Четвёртое» (:45-48) требует считать ослаблением любую правку защищённой части, в том числе ужесточение, а здесь добавление шага, повышение яруса и меньший тайм-аут свободны — по решению дирижёра, но расхождение с текстом ADR не записано."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Добавочный шаг cargo идёт без гигиены встроенных шагов cargo. crates/dacc-cli/src/gate/extra.rs:79 и :46 берут tree_command (runner.rs:31), а не cargo_command (runner.rs:15-21): нет CARGO_TARGET_DIR — шаг яруса commit в хуке собирает выгруженное дерево с нуля в его target на каждом коммите; нет RUSTUP_AUTO_INSTALL=0 — cargo +tc в хуке может скачивать тулчейн, чего встроенные шаги не допускают. Исправить: для программы cargo ставить каталог сборки калитки (например target/gate-*/extra) и RUSTUP_AUTO_INSTALL=0, или назвать в README."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 14),
);
