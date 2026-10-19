use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-walk-all-targets",
    title: NonEmptyStr::new("Ревью обхода целей крейта"),
    angle: NonEmptyStr::new(
        "Видит ли проверка все цели cargo члена, не считает ли файл дважды, отказывает ли на нечитаемой цели, как классифицированы новые файлы и что меняется для проектов на 1.0."
    ),
    work: crate::work::w_walk_all_targets,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("37708aa90b9715456767ccd867899c729c078d2d")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "walk_crate обходит каталог корня и, если они не внутри обхода, tests/, benches/, examples/ и файл build.rs; повторы снимает dedup, поэтому корень lib.rs в каталоге крейта не считает цель дважды. Нечитаемая или висячая ссылка build.rs — ошибка, а не пропуск; каталог с именем build.rs не цель. Макрос, шаг rules калитки и status зовут один обход, и вывод для всех трёх меняется одинаково."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 37708aa (walk.rs, check.rs) и тестами walk_targets, gate_walk_targets и макроса: 10 из 12 и 2 из 3 красны на родителе."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "benches/, examples/ и build.rs — производственный код по умолчанию; тестовыми их делает поле tests правила. Пути целей, переопределённые в Cargo.toml (path у [[bench]], build = …), не разыскиваются; изменение только этих файлов не перезапускает check_crate!(), его ловит калитка — как и для tests/."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято: обе границы названы в walk.rs, документации макроса, s-rules-entry.md и заметке перехода u-1-1-0-walk-all-targets, где перечислены три пути для новых нарушений у проектов на 1.0."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Первый снимок ca6b5ce предшествовал приземлению w-status-rules-note; проверка должна называть приземляемое дерево."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Снимок 37708aa отличается от ca6b5ce ровно на 68d341e..83af460: диффы без строк index совпадают."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
