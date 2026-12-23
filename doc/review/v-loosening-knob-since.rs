use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-loosening-knob-since",
    title: NonEmptyStr::new("Ручки ослабления 1.2 без обратной силы"),
    angle: NonEmptyStr::new("Круг 1 — reviewer Opus по c104bf4: классификация ручек сверена по коду v1.1.0, пути суда найдены grep-ом; регрессию свежего приземления подтвердила проба на тестовой машине. Круг 2 — verifier Opus по 3331205, узко: закрытие находок, History ⊂ Fresh, мутация начального приземления, проба предпроверки work done -- <пути>. Тексты и правки P3 круга 2 (56b4e93) сверил дирижёр. Прогоны и мутации — по логам автора, push-check — на живом репозитории."),
    work: crate::work::w_loosening_knob_since,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("56b4e930c54ede3cdca73177aaee24a375d1dc9d")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P1] Круг 1. Свежее приземление (work land, work done, land_rights) в дереве с закреплением 1.1.0 сажало ослабление ручки 1.2 без права loosen и без подписи. Это регрессия c104bf4: на родителе был отказ loosen-denied."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 3331205: loosening::Judgement { Fresh, History }, свежее приземление и индекс судят всегда; тесты a_fresh_land_judges…, a_fresh_land_requires_the_signature…, a_fresh_done_judges…; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1. Тексты расходились с кодом: CHANGELOG, u-1-2-0-quality-files («even one made before 1.2.0»), шапка loosening.rs, version.rs."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 3331205: тексты приведены к коду; сверено кругом 2 и дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1. В red-цикле не было ручек harness_false_targets и commit_test_profile."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 3331205: оба случая в цикле, мутации их выноса убиты; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1. В u-1-2-0-tests-floor и u-1-2-0-harness-targets не было оговорки о закреплении."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 3331205 и 56b4e93: одна фраза в четырёх записях; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1. Тест моделировал инструмент 1.1, а не окно перехода."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 3331205: set_tool_version(\"1.2.0\"); сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2. Предпроверка work done -- <пути> судила кандидата как History. При закреплении 1.1.0 калитка проходила целиком, и отказывал только хук: код 4 вместо раннего WORK REFUSED. Дыры нет."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 56b4e93: кандидат судится Fresh; тест a_done_with_paths_pre_checks…, мутация убита; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2. Склейка «); The range checks» в u-1-2-0-harness-targets."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 56b4e93; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2. Мутация landing_only(judgement) → History в начальном приземлении выжила."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта как эквивалентная: начальное приземление требует ввода admission_approved_through, а это ручка 1.0, которая судится и при History (loosening/cutoff.rs). Ослабление непусто при обоих решениях, право и подпись проверяются одинаково; различие возможно только при начальном приземлении слиянием. Тест не нужен; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Дирижёр. red-before в диапазонном режиме не накладывает loosening_cases/main.rs (в нём нет #[test]): новый модуль knob_since_loosening там бы не исполнился."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 56b4e93: тесты перенесены в tests_floor_loosening.rs; модель красного прогона на 57e59d9 упала на утверждении (лог knob-since/r2-model.log); сверено дирижёром.") },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
