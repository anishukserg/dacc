use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-marker-near",
    title: NonEmptyStr::new("Ревью меры MarkerNear"),
    angle: NonEmptyStr::new(
        "Ищется ли пометка только в комментариях, честно ли считается окно, доказано ли направление ослабления маркера и повторяет ли мера формат ForbiddenPattern."
    ),
    work: crate::work::w_rule_marker_near,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("7c6ddca2f5a25117a67dab1b41b30b111e9b5fc7")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Пометка ищется во всех комментариях лексера, включая документационные, и не ищется в строках и #[doc]; близость судится по строке самой пометки, окно двустороннее и включительное, арифметика насыщающая; маркер, содержащий прежний как подстроку, строже — доказано перебором, иное изменение маркера — ручка; общий код вынесен в judge.rs, сообщения ForbiddenPattern побайтно прежние; пустая область покрыта rule-scope-empty."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 6983292 (marker.rs, loosen.rs, judge.rs) и сверкой S2 7c6ddca: patch-id изменения до и после перебазирования совпадает."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Окно для пометки 0 осмысленно (та же строка), а сканер отвергал нулевую меру — введён тип параметра Count; это изменение открытого API Ty для исчерпывающих сопоставлений."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято; названо в записи перехода u-1-1-0-marker-near."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Окно считается строками файла, а не структурой кода: тестовый модуль в нескольких строках от вхождения в коде может нести пометку, и смысл пометки не читается."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято как названная граница в заголовке marker.rs и в материале среза."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
