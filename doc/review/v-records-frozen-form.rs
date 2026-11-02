use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-records-frozen-form",
    title: NonEmptyStr::new("Форма записей: макросы, читатели секции, образец и заморозка"),
    angle: NonEmptyStr::new("Прочитал макросы всех видов, раскрытие секции, читателей `;`, образец, сверку хэша, запись upgrade, фасад и решение 76. На своей копии снимка поставил секцию в 38 записей 13 видов, пустую и непустую, и сравнил 43 команды чтения с образцом без секций: пустая меняет только текст show, непустая только refs и show. Там же завёл живое поле в LimitationOptional: clippy с профилем образца молчит, значение доходит до записи, а новое обязательное поле в Thrust ломает образец. Логи автора прочитал дайджестом, таблицу порч целиком не повторял, gate прогонял автор."),
    work: crate::work::w_records_frozen_form,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("426aa5cd1a33668bcae4ac687d199e6fc14d4425")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("Поле, заданное в секции дважды, собиралось без единого предупреждения, и побеждало последнее значение; в обязательных полях это E0062. Присваивание, которым автор обошёл clippy::needless_update, ослабило форму."),
            state: FindingState::Resolved { note: NonEmptyStr::new("В раскрытии появилась строка-шаблон с именами полей: повтор теперь E0025. Атака compile_fail,E0025 была красной до правки, контроль держит значение.") },
        },
        Finding {
            text: NonEmptyStr::new("Фасад обещает переэкспорт всех типов схемы, а запись upgrade велит писать <Name>Optional::NONE, но 13 типов секций из dacc не назывались; проект с единственной зависимостью от фасада не мог их написать."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Все 13 экспортированы, тест фасада называет их и собирает запись макросом с секцией.") },
        },
        Finding {
            text: NonEmptyStr::new("Исход работы утверждал больше сделанного: секцию получают не все макросы, non_exhaustive получили не все перечисления. Решение 76 молчало о rule!, intake! и guarantee!."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Исход переписан по факту, в решении названа новая ветвь макроса для этих трёх.") },
        },
        Finding {
            text: NonEmptyStr::new("Решение 76 было помечено Breaking::No, хотя форма один раз требует двух правок кода вне реестра: запасная ветвь в сопоставлении и поле optional в литерале. Прежние 19 решений с такими правками помечены Yes."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Поставлен Breaking::Yes с двумя шагами миграции. Записи реестра править не нужно: это проверено образцом и записями DACC.") },
        },
        Finding {
            text: NonEmptyStr::new("Образец выявил прежние дефекты вне этой работы: ls adr у SupersededBy печатает вместо статуса обломок пути, ls invariant у многострочного статуса печатает мусор и ломает строку. Подтвердил на своём прогоне."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Не чинится здесь: выносится отдельной работой w-ls-status-value до выпуска 1.1.") },
        },
        Finding {
            text: NonEmptyStr::new("Образец заморожен в прежней форме, с 10 строками include и прямыми зависимостями. Решение 76 вводит одну строку и фасад, и эта форма станет основной, а заморожена она ещё не будет."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Условие следующей работы w-registry-one-include: обе формы собираются и обе заморожены. Заморозка остаётся правилом, а не невозможностью: хэш лежит в том же дереве, и это названо в GUARANTEES.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
