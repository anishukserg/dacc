use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-nextest",
    title: NonEmptyStr::new("Независимое ревью шага тестов калитки через cargo nextest"),
    angle: NonEmptyStr::new(
        "Два круга: снимок e121790 (один блокирующий регресс, две мелочи) и снимок 0a67f12 (закрыты). Чтение диффа шага, очистки окружения, digest списка и свидетельства итога, записей upgrade и limitation, workflow; собственная враждебная проба настоящей калиткой на проекте с падающим тестом и настройкой .cargo/config.toml, на обоих снимках. Поэлементная сверка дерева со снимком через write-tree. Порчи автора, замеры времени и памяти, пробы псевдонимов fmt, clippy и deny, настоящий бенч AngaraBase и полный прогон workspace ревьюер не повторял. Workflow на GitHub никто не запускал."
    ),
    work: crate::work::w_gate_nextest,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("0a67f1299554bb14bc7bc0c0a3def9f0d1e09f1b")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Регресс: cargo test встроенная команда, и псевдоним её не перекрывает, а cargo nextest внешняя. На снимке e121790 проект с падающим тестом и [alias] nextest = [\"version\", \"--help\"] в .cargo/config.toml получал GATE OK, выход 0, без единого запущенного теста; прежний шаг на том же дереве давал выход 101. Тесты автора настройку cargo не рассматривали."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На снимке 0a67f12 после успешной команды шаг требует в журнале итог nextest, а число берёт разбор digest, как у атак. Та же проба даёт GATE FAIL с названной причиной и настройкой, контроль без настройки по-прежнему называет упавший тест, нулевой итог проходит. Тест пробным проектом есть; порча, снимающая проверку, по отчёту автора краснит ровно его. Граница названа: дерево, что печатает итог своей программой, этим не ловится."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Дыра, что была и раньше: runner = \"true\" в .cargo/config.toml даёт зелёный шаг с 0 тестов и на новом шаге, и у прежнего cargo test (выход 0). Автор по этому поводу проверил псевдонимы остальных внешних подкоманд: fmt, clippy и deny тоже зеленеют."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Не регресс этой работы и в ней не закрывается. Записано как l-cargo-config-substitutes с планируемой работой w-gate-tests-floor и названо в upgrade. Проба runner повторена на снимке 0a67f12: зелёная."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Цель harness = false с main, молча отвечающим на --list и падающим при запуске, не исполняется и даёт зелёный шаг; прежний шаг её запускал. Запрет таких целей отказал бы главному потребителю: у AngaraBase их десять, все на criterion."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Принято как названная граница: l-nextest-harness-silent и четыре формы целей в upgrade. Случай требует main, разбирающего --list. Автор проверил настоящий wal_append_bench: один тест перечислен и запущен, выход 0. Совместимость libtest-mimic подтверждена документацией nextest, не запуском."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Настройка дерева не меняет вердикт: повторы, фильтр по умолчанию, уровни вывода и остановка на первом провале закреплены флагами, профиль и прочее — очисткой окружения NEXTEST* и __NEXTEST*."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Настройка AngaraBase подтверждает выбор: в default у него retries = 0 и группы тестов, которые продолжают действовать, а default-filter стоит только в профиле fast. Остались политикой проекта и названы в upgrade: on-timeout = \"pass\" и nextest-version. Дерево DACC сверено со снимком, ни одного отличия."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Отказ листинга и старый nextest читаемы: digest называет бинарь и причину; на незнакомый флаг clap отвечает громко."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "digest_list.rs склеивает причину с заголовком и сокращает путь. По журналу изменений nextest самый новый флаг шага, --cargo-message-format, с 0.9.123; запускалось только на 0.9.137, это названо в upgrade. Тест незнакомого флага порчей не проверен: окно строк назвало бы флаг и без digest. Формулировка upgrade разделена: subject одной фразой."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Outcome планируемой w-gate-tests-floor обещает, что пол поймает дерево, печатающее итог своей программой. Такая программа напечатает любое число, а пол лежит в том же дереве."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На дерево этой работы не влияет: это текст плана, и работа не сделана. Формулировка поправляется коммитом плана сразу после приземления, чтобы не менять проверенное дерево."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Цена: новый обязательный инструмент и время шага."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "По замеру автора медиана шага 172,7 с против 84,0 с, четыре пары вперемешку на загруженной машине; нагрузка перед прогонами nextest в среднем была ниже, смещение в его пользу. Двенадцать зелёных прогонов, два под посторонней нагрузкой. Пик памяти по free у nextest в двух прогонах из четырёх выше, по собственному поддереву процессов равен: вывода о памяти этот замер не даёт. Ревьюер не повторял."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
