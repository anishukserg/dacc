use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-scope-knob-direction",
    title: NonEmptyStr::new("Ревью направления ручки области"),
    angle: NonEmptyStr::new(
        "Ослабляет ли храповик то, что правило видит меньше кода: сужение, переписанный и смешанный шаблон, порядок и повторы элементов, все меры с областью, оба пути проверки, честность заметок перехода."
    ),
    work: crate::work::w_scope_knob_direction,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("882e54ae83e0e09952cb8479a6b26a657f7b6c7d")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "scope_change сравнивает наборы текстов включающих шаблонов и исключений, без порядка и повторов: снятый включающий шаблон и добавленное исключение — Narrower, ручка scope narrowed на каждое; сужение вместе с расширением (переписанный шаблон) — Incomparable, одна ручка scope changed; только расширение — пусто. Консервативно в сторону ослабления: расширением признано лишь то, что расширяет наверняка. Ручки мер с областью (ForbiddenPattern, MarkerNear, PatternInventory) идут через один scope_knobs; прочие ручки направлений (window widened, allowed widened, kinds narrowed, production_only enabled) проверены и верны."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 882e54a (glob.rs, loosen.rs) и тестом scope_knob_direction: 9 из 10 красны на родителе ecaa001, через хук и msg-check --range."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Первый снимок a8597df добавлял заметку перехода о «молчаливом сужении с 1.0», но в 1.0.0 нет ни одной меры с областью: дефект жил только в невыпущенном коде, а три невыпущенные заметки 1.1 называли обратное направление. Ошибка постановки задачи проверяющим."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("В снимке 882e54a лишняя заметка удалена, заметки forbidden-pattern, marker-near и pattern-inventory исправлены на месте; word-diff подтверждает правку только слов направления."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Раздел 7 doc/slice/s-rules-entry.md ещё называет более широкую область мягче; файл правит невыпущенная работа w-rule-scope."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Передано w-rule-scope: она выравнивает свои ручки членов и области и этот раздел к исправленному направлению."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
