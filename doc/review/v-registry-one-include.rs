use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-registry-one-include",
    title: NonEmptyStr::new("Одна строка include и реестр на одном фасаде"),
    angle: NonEmptyStr::new("Прочитал перепись лексем, запись файлов, фасад, манифесты, образец фасада, запись upgrade и строку GUARANTEES; тесты скана читал по таблице порч, а не построчно. На копии снимка 06a5348 перевёл настоящий реестр doc/ (857 файлов) на зависимости dacc, chrono и dacc-access и на dacc::emit_registry плюс dacc::emit_markup: cargo check -p dacc-doc --lib прошёл без правок фасада и шаблонов. Проверил, что span-locations объявлен для опубликованного dacc-scan, что текстовые читатели инструмента называют слои только в тестовых данных, и как устроен build.rs настоящего пилота B. Прогоны и порчи повторял автор, логи я читал дайджестом."),
    work: crate::work::w_registry_one_include,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("97e72e884c57f87d8ca94dccfa9988a1b8c92754")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("Умолчание разметки в первом снимке затирало anchors.rs, который build.rs записал сам до вызова dacc_scan::emit_registry: память процесса знала только emit_markup и emit_anchors. Это нарушало условие работы о прежней форме и держалось на глобальном состоянии."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Память убрана. Умолчание пишется, если файла нет или он несёт метку, любой другой файл не трогается. Тест на файл проекта был красным до правки; цена правила названа в output.rs.") },
        },
        Finding {
            text: NonEmptyStr::new("cargo dacc work new пишет запись прямой формы, поэтому в реестре на одном фасаде новая запись не собирается. Сквозной ритуал (gate, review, work done) на таком реестре тоже не проверен."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Вынесено в w-project-init: без этого первая работа нового проекта не соберётся. Граница до тех пор названа в GUARANTEES.") },
        },
        Finding {
            text: NonEmptyStr::new("Низкоуровневые функции dacc_scan, из которых собран build.rs настоящего пилота B, ни один образец не замораживает: она не зовёт emit_registry, и обещание решения 76 на такую форму не распространяется."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Решено в пробном переводе: пилот B переходит на dacc::emit_registry и этим попадает под замороженную форму.") },
        },
        Finding {
            text: NonEmptyStr::new("Отказ на нелексируемом порождённом тексте идёт через ScanError::Parse, и его подсказка советует править синтаксис файла, хотя причина в генераторе."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято как есть: причина названа в detail, а случай означает дефект самого скана и наружу выйти не должен.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
