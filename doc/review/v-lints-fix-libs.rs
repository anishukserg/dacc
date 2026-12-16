use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-lints-fix-libs",
    title: NonEmptyStr::new("Сверка P2 партии 2: 7dd0e4c закрывает находку — put!/putln! в dacc-access пишут только в String и не глушат Result"),
    angle: NonEmptyStr::new("Сверка P2 партии 2, узкий круг: только находка [P2] о sink.rs и коммит 7dd0e4c (дифф a8990ab..7dd0e4c в crates/dacc-access). Сверено: sink.rs:8-17 — функции put/putln принимают &mut String и fmt::Arguments, Result нет, пишут через push_str; sink.rs:19-30 — макросы тонкие обёртки над $crate::sink::put/putln; из json.rs, markdown.rs, xml.rs снят use std::fmt::Write. Проба: put!/putln! в Vec<u8> и put!(std::io::stdout(), ..) в json.rs — 3 ошибки E0308 на sink.rs:21 и sink.rs:28, проба откачена. grep unwrap_or_default|.ok()|let _ по crates/dacc-access/src — пусто. Новых #[expect]/#[allow] нет (единственный expect json.rs:15 — из 78d8cc6), LINT-DEBT в dacc-access — 0. Дампы json/xml/md исполнителя (837/405/1689 байт, old и new) совпали по cmp. clippy -p dacc-access --all-targets -D warnings — чисто; test -p dacc-access — 8 passed."),
    work: crate::work::w_lints_fix_libs,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("7dd0e4ceceda387243f6ebb91e1d8fc502fcc4f3")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P3] Тавтологичный assert вместо называния типа. crates/dacc/tests/facade.rs:269-270: `let no_buf: Option<dacc::MeasureBuf> = None; assert!(no_buf.is_none());` — проверка истинна по построению и выглядит как утверждение о поведении, хотя тест лишь называет тип фасада. Сценарий: читатель или будущий ревьюер принимает её за проверку MeasureBuf, а при снятии строки ничего не краснеет. Исправить: назвать тип без утверждения, например `let _: fn(dacc::MeasureBuf) = drop;`, или оставить строку с комментарием, что assert только удерживает имя типа."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыто в 82dcd95: crates/dacc/tests/facade.rs:269-270 — комментарий и `let _: fn(dacc::MeasureBuf) = drop;`, утверждения нет, тип назван."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Пара let_underscore_must_use в dacc-access снята обходом, а не исправлением. crates/dacc-access/src/sink.rs:5-17: макросы put!/putln! раскрываются в `$dst.write_fmt(..).unwrap_or_default()` — тот же отброс Result, что `let _ =` (deny) и `.ok()` (unused_result_ok — forbid), только линт его не видит; корневой #![expect(clippy::let_underscore_must_use, LINT-DEBT: 30)] снят (lib.rs), 30 мест в json.rs, markdown.rs, xml.rs. Бриф относит «глушение ошибки» и «перенос в макрос» к спорным парам, которые не коммитят снятыми. Поведение сейчас прежнее: все цели — String, аргументы — str и числа. Пробел: put! принимает любой приёмник с write_fmt, и io::Write (файл, stdout, Vec<u8>) соберётся без единого предупреждения, а ошибка ввода-вывода пропадёт молча; комментарий модуля обещает String, тип этого не держит. Исправить: писать без Result, например `fn put(out: &mut String, args: fmt::Arguments<'_>) { out.push_str(&args.to_string()); }` (невозможная ошибка Display — паника, как у format!), или хотя бы привязать приёмник к String (`let dst: &mut String = &mut $dst;`) и решением дирижёра признать отброс законным; вернуть атрибут — только с Dacc-Loosen по решению владельца."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыто в 7dd0e4c: crates/dacc-access/src/sink.rs:8-17 — put/putln принимают &mut String и fmt::Arguments, без Result, запись через push_str; sink.rs:19-30 — put!/putln! раскрываются в $crate::sink::put/putln(&mut $dst, format_args!(..)), unwrap_or_default/.ok()/let _ в crates/dacc-access/src нет; запись в Vec<u8> или stdout не собирается (E0308 на sink.rs:21, sink.rs:28); вывод json/xml/md на фикстурах побайтно прежний."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 16),
);
