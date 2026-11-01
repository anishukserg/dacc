use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-access-budgets",
    title: NonEmptyStr::new("Независимое ревью потолка ответов читающих команд и свёртки digest"),
    angle: NonEmptyStr::new(
        "Два круга: снимок 1c1c1cc (две находки) и снимок 50d61c8 (обе закрыты). Снимок daed05e отличается от 50d61c8 одной строкой документации: ссылка в registry_view.rs, которую нашёл шаг cargo doc при приземлении; сверено git diff, автор прогнал cargo dacc gate --full. Чтение form.rs и digest_view.rs; собственный скрипт по всем 200 журналам AngaraBase; враждебные журналы; show, refs, find, brief и where на дереве DACC в тексте, JSON и XML; настоящая ошибка rustc и настоящий nextest через раннер на копии дерева AngaraBase. Порчи автора и полный прогон workspace ревьюер не повторял."
    ),
    work: crate::work::w_access_budgets,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("daed05e94ffc8e3da3cd328021a52e07322b1940")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Свёртка спрятала места, и --full их не возвращал. В журнале 112 строк об одном крейте, а digest --full давал одну строку с первым местом, JSON --full — одну запись с count 112. Настоящий rustc: 12 ошибок дали 3 строки при truncated false, без подсказки. Агент обязан исправить все места, а до этой работы digest их называл, и ему оставался бы разбор сырого журнала."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На снимке 50d61c8 обычный ответ называет до трёх мест: при ×3 все, при ×6 три и +3 more. С --full текст называет каждое место, JSON даёт 583 записи на журнале с 583 ошибками, сумма count 583, поля прежние. Строка places и путь стоят перед вердиктом и при truncated false, у run путь — журнал прогона. Отступление автора принято: подсказка стоит там, где различных мест больше названных, поэтому повтор одного места на lib и lib test её не даёт, терять там нечего. JSON без --full подсказки не несёт, потому что новых полей у сообщения быть не должно, но count больше единицы виден."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "cargo dacc run test --full уходил в cargo и давал RUN FAILED с его отказом, хотя у остальных команд агент видит --full."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На снимке 50d61c8 отказ кодом run-arg-refused, выход 2, текст называет digest журнала. У map, ls и state --full отказывает прежним отказом формы."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Потолок и правдивость на настоящих журналах."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Свой скрипт по 200 журналам на снимке 50d61c8: ни одного ответа больше 8192 байт в тексте и JSON, JSON разбирается у всех, errors, failed_tests, warnings, passed, ignored и suppressed равны значениям при --full, ложных зелёных нет, source и suppressed есть в каждом ответе. Усечено 51 в тексте и 52 в JSON. Журнал с 583 ошибками: 8131 байт вместо 106276, подвал называет 583 errors и 30 warnings. Самый долгий digest 0,11 с."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Враждебные входы: потолок и порядок важности."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Пробы на круге 1, код усечения на круге 2 не менялся по сути. 1000 упавших тестов с кириллицей: текст 8174, JSON 8061 байт, числа точные. Заголовок на 24 КБ: обрезан по границе символа с многоточием, вторая ошибка видна. Ошибка в конце после 800 предупреждений: первой строкой. 600 разных ошибок и упавший тест: тест в списке не поместился, но подвал и вердикт его называют. Каталог из девяти журналов: 8187 байт. Граница названа автором: путь в тысячи байт фиксированную часть не ужмёт."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Команды реестра на дереве DACC."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "find dacc: 8165 байт в тексте и 8119 в JSON при 82734 с --full; shown 58 of 808, подсказка называет более узкий запрос, --full отдаёт все 808. show длинной записи ревью: 7984 байта и shown 64 of 296 строк. refs, where и brief до потолка не доходят, а поля shown, total и truncated у них есть. where в XML разбирается. map, ls и state не тронуты."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Раннер на настоящем проекте после этой работы."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Копия AngaraBase: run nextest --offline --profile quiet -p engine-utils дал passed 256, skipped 2, RUN OK. run check с внесёнными ошибками дал код E0425, места и подсказку places. Правка в копии откачена. Слово skipped у nextest и ignored у libtest печатаются верно, поля JSON те же."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Память разбора: места хранятся для каждого повтора."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Автор замерил 61 МБ на журнале 28 МБ с 400 000 ошибок в отладочной сборке; ревьюер не повторял. На 200 настоящих журналах заметной задержки нет. Журнал больше 28 МБ не проверялся ни автором, ни ревьюером."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
