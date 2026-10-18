use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-scope",
    title: NonEmptyStr::new("Ревью охвата правила: члены, область, FileBytes"),
    angle: NonEmptyStr::new(
        "Действует ли правило ровно там, где названо: имя члена, область у мер без своей, отказ без имени, опечатка в члене или области, долг вне охвата, независимость перекрытых правил, направление ручек охвата, совместимость прежних записей."
    ),
    work: crate::work::w_rule_scope,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("731274cbcf07e25028ff0b89698b84b32616dc54")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Охват — поля правила, а не параметры меры: прежние записи rule! и проекции собираются и пишутся побайтно как раньше. Перечень мер, принимающих члены и область, закрыт; область у мер со своей областью и у мер одного корня — отказ, а не молчание. check_member берёт имя у cargo (макрос) или из снимка (калитка), без имени правило с членами отказывает; скан отказывает члену вне снимка; rule-scope-empty считает члены вместе с областью; запись dacc.allow на файл вне охвата — отказ; меры формы судят только файлы охвата, перекрытые правила судятся независимо."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка 731274c (reach.rs, check.rs, shape.rs, loosen.rs, dacc-scan rules/reach.rs, gate/rules/scope.rs, макрос) и тестами rule_scope, gate_rule_scope, rule_record_reach."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Первый снимок cc9be7a называл ослаблением расширение охвата, следуя ошибочному тексту решения 68: сужение r-file-size до «всё, кроме src/query» вместе со вторым правилом на 800 строк поднимало предел без трейлера. Автор вынес это проверяющему, а не исправлял молча."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Решение 68 исправлено (ecaa001), направление мер с областью исправила работа-дефект w-scope-knob-direction (72e718a); в 731274c members_knobs и reach_scope_knobs переиспользуют scope_knobs: убранный член, переход ко списку и сужение области — ручки, расширение бесплатно; перевёрнутые тесты красны на прежнем направлении."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Исход работы обещал прежний замысел и прежнее направление («FileLines получает предел в байтах; сужение — ужесточение»)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("В 731274c исход назван так, как сделано: охват членами и областью, FileBytes отдельной мерой, сужение — ручка ослабления."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Rule в dacc-rules стал non_exhaustive с новыми полями, у dacc_work::Rule и ScannedRule новые поля, у MeasureOf новый вариант FileBytes: литералы и исчерпывающие match внешних потребителей ломаются."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято для 1.1: перечислено в заметке перехода u-1-1-0-rule-scope с указанием, что дописать; Rule::new и with_members/with_scope заменяют литерал."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
