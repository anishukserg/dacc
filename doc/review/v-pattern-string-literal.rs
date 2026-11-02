use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-pattern-string-literal",
    title: NonEmptyStr::new("Независимое ревью строковых литералов в шаблоне лексем"),
    angle: NonEmptyStr::new(
        "Два круга: снимки d94cbae и 2240bd1. Чтение атома, значения, разбора и правок лексера. Своя проба на копии d94cbae: таблица из 35 шаблонов, 17 сопоставлений и 11 переходов храповика, всё по норме; перебор с production_only (200 тысяч пар, по 4 текста, слова и атомы) — потерь и сдвигов нет. Отдельно проверено, что `direct_env_guard` обрезает файл на первом #[cfg(test)]: свой скрипт дал те же 24 места вне тестового кода. На последнем снимке сверено равенство дерева и снимка и прочитан дифф круга. Полный прогон workspace (2075 пройдено, 0 упало) и таблицы порч дал автор, я их не повторял."
    ),
    work: crate::work::w_pattern_string_literal,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("2240bd14785baf62f21267e6faf72c7e3793f0e9")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "План обещал больше, чем сделано: решение 70 и срез говорили, что пять гейтов AngaraBase переносятся без скриптов. Проверка pg_catalog. в pg_leak_deny на настоящем дереве покрыта на 2 строки из 6: литерал сопоставляется целиком или по началу, поиска внутри строки нет."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Атома «содержит» нет ни в решении 70, ни в пункте X1 пилота, и я решил его не добавлять. Срез, решение, работа и запись upgrade теперь называют эту границу; проверка остаётся скриптом."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Постоянный перебор храповика не покрывал production_only: граница, оставшаяся после ревью альтернатив."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Добавлены тексты с тестовым элементом и алфавиты, у которых вариант ложится через границу тестового кода: автор показал, что мой образец этого не давал. Перебор не ловит порчи самого выбора, поэтому добавлен независимый эталон выбора. Граница: один вид тестового элемента, `mod tests` и `cfg(all(test, ...))` в перебор не входят."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Запись атома в обычной строке rule! с неэкранированной кавычкой падала сырой ошибкой syn: ловушка того же рода, что и \\|."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Ошибка разбора подсказывает сырую строку и обратную черту. Ложная подсказка при другой причине отказа возможна, как и у \\|; автор это назвал."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Запись upgrade работы w-pattern-alternation говорит, что перебор покрывает только слова. После этой работы это устарело."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Автор запись приземлённой работы не менял и правильно это назвал. Её правит работа w-pattern-gap, последняя, что расширяет перебор, одной фразой на весь язык шаблона."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
