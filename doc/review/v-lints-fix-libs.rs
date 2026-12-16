use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-lints-fix-libs",
    title: NonEmptyStr::new("Партия 1 (ecda9ec, 0f49d7b, dd7ff17): линты dacc, demo-product и dacc-derive исправлены без изменения поведения и без нового долга; одна находка P3 — тавтологичный assert в facade.rs"),
    angle: NonEmptyStr::new("Партия 1, круг 1: дифф 3d34c06..dd7ff17 против исхода doc/work/w-lints-fix-libs.rs и решений дирижёра 1-6 брифа. Проверка в отдельной рабочей копии на dd7ff17 (правки партии 2 в дереве не влияли). check_args (crates/dacc-derive/src/lib.rs:167-169): перечень Group | Punct | Literal вместе с Ident покрывает все четыре варианта proc_macro::TokenTree, ветка и текст отказа прежние, other.span() тот же. facade.rs: if let вместо match с _ на LimitationStatus равносилен (:190-194, :207-211); алиасы via_core/via_knowledge/via_work берутся из dacc::__layers (:239-241), путь слоя проверяется по-прежнему; pub(crate) — на функциях закрытых модулей теста; remove_dir_all(..).unwrap_or_default() — то же игнорирование ошибки уборки, что и let _. attack_messages.rs: assert_governed_refused_with был дословной копией assert_refused_with, слияние ничего не потеряло — три проверки (неуспех, точный текст error: message, ровно одна ошибка) на месте (:104-119); мутация двух ожидаемых текстов (governed_by_with_a_number, a_keyword_id) — оба теста красные с «нет отказа макроса», откат зелёный; уборка каталога до проверок безопасна, stderr в сообщении assert; to_string_lossy в {derive:?} для UTF-8 пути даёт тот же TOML. demo-product: Debug и #[must_use] на is_executable аддитивны, вызовов в дереве нет; три doc_anchor (plan-ir, plan-ir-nonempty, page-header) на месте, скан demo-doc собирается; документация по-русски и по делу. Новых #[expect]/#[allow]/#![..]/cfg_attr/saturating_* в диффе нет; LINT-DEBT: crates/dacc 6→0, crates/dacc-derive 6→0, examples/demo-product 3→0. cargo clippy -p dacc -p dacc-derive -p demo-product -p demo-doc --all-targets -D warnings — чисто; cargo test тех же — зелёный (facade 12, attack_messages 8, demo-doc 6); cargo semver-checks -p dacc --baseline-version 1.1.0 — 229 pass, no semver update required. Файлы ≤ 341 строк."),
    work: crate::work::w_lints_fix_libs,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("dd7ff171f1643be9090acf03baec4d98cc08deb8")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P3] Тавтологичный assert вместо называния типа. crates/dacc/tests/facade.rs:269-270: `let no_buf: Option<dacc::MeasureBuf> = None; assert!(no_buf.is_none());` — проверка истинна по построению и выглядит как утверждение о поведении, хотя тест лишь называет тип фасада. Сценарий: читатель или будущий ревьюер принимает её за проверку MeasureBuf, а при снятии строки ничего не краснеет. Исправить: назвать тип без утверждения, например `let _: fn(dacc::MeasureBuf) = drop;`, или оставить строку с комментарием, что assert только удерживает имя типа."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 16),
);
