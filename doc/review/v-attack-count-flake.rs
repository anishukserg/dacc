use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-attack-count-flake",
    title: NonEmptyStr::new("Ревью детерминированного числа атак"),
    angle: NonEmptyStr::new(
        "Найдена ли причина, а не подобрана заплатка; может ли загрязнённый журнал атак записать неверный пол; что осталось недоказанным."
    ),
    work: crate::work::w_attack_count_flake,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("745508969a807320918932da95a465701b687fe2")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Механизм воспроизведён: два прогона калитки над одним каталогом сборки пишут в один журнал атак, File::create усекает его без дозаписи, и хвост первого прогона остаётся за концом второго — число плывёт на неизменном дереве, а raise_floor мог записать его в dacc.toml. Исправление: блокировка каталога сборки на весь прогон и проверка целостности журнала (повтор блока крейта, хвост после итога, рассогласование running и строк — отказ, текст которого не содержит «above the exact floor»)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено отчётом воспроизведения, четырьмя красными до исправления тестами gate_attack_log и сверкой S 5a5debf и S2 7455089 по хэшам файлов."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Исходный случай 64 при поле 60 не доказан: его журнал не сохранился; механизм даёт симптом того же класса, но совпадение не показано. Подсказка о двух блоках doctest-ов dacc_work, переданная проверяющим, оказалась ошибкой чтения и отвергнута."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято как честная граница: исправление закрывает воспроизведённый механизм и делает любой загрязнённый журнал громким отказом."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Остались: каталоги выгрузки дерева проверки удаляются и выгружаются до взятия блокировки — два одновременных приземления в одном git-каталоге могли бы подменить друг другу файлы (не воспроизведено); атака в корне крейта (без имени элемента) не входит в счёт пола."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Будут заведены заявками после приземления."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
