use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rule-test-paths",
    title: NonEmptyStr::new("Ревью тестовых путей правила"),
    angle: NonEmptyStr::new(
        "Одна ли классификация тестов у правила во всех местах суждения, не бывает ли поле молча бездейственным, верно ли направлена ручка, нет ли обхода через production_only и через перенос обхода каталога."
    ),
    work: crate::work::w_rule_test_paths,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("c90752fea9ad0f54f278a531cb8c16b60d659898")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Reach::is_test_path (встроенный test_path или шаблон поля tests) считается раз на файл и правило и питает все места суждения: меры формы (тестовый предел FileLines, TestLocality), фильтр production_only судей, применимость записей dacc.allow и счёт файлов rule-scope-empty. Перечень мер закрыт (tests_refusal): поле берут FileLines, TestLocality и меры с шаблоном только при production_only=true; бездейственное поле и исключение `!` — отказ, один и тот же в разборе проекции, Rule::validate, скане записи и check_member. Ручка: добавленный шаблон — tests widened, переписанный — tests changed, снятый бесплатен; production_only из true в false с полем tests отказывает, пока поле не снято, что бесплатно."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Подтверждено чтением снимка c90752f (reach.rs, check.rs, shape.rs, loosen.rs, dacc-scan rules/reach.rs) и тестами test_paths, test_paths_tests, loosening_rule_tests, gate_rule_tests_field, rule_record_tests_field; 7 из 9 тестов раскладки AngaraBase красны до реализации."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Обход каталога перенесён из check.rs в новый walk.rs ради предела строк; перенос мог бы незаметно изменить, какие файлы сканируются."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Сверено построчно: всё снятое из check.rs есть в walk.rs, кроме видимости pub(crate) у walk_crate и relative_text и замысленных правок классификации."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Классификация своя у правила, а скан читает только литералы: проект с общей раскладкой тестов повторяет один список tests в каждой записи rule!, что его различает; отказ rule-scope-empty, когда тестовые пути поглотили всю область правила с production_only, называет область, но не tests."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято как цена решения 68 (параметр правила, не константа проекта); число повторов покажет пилот AngaraBase. Отказ при поглощённой области срабатывает, текст лишь не называет причину."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 10, 19),
);
