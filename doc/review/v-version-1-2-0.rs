use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Reviewed, Reviewer};

dacc_knowledge::review!("v-version-1-2-0",
    title: NonEmptyStr::new("Версия 1.2.0"),
    angle: NonEmptyStr::new("Ревьюер прочитал дифф 39f9fdf и сверил его построчно с патчем прогона. Он прошёл по всем местам с «1.1.0» и разделил их на «сменено здесь», «в работе выпуска» и «остаётся по смыслу» (порог COMPAT_FLOOR, история, данные тестов). Он проверил, что контроль tool_tree_compat не вакуумный: PIN=1.1.0 совпадает с закреплением дерева, NEWER=1.2.0 — литерал. Прогоны (nextest workspace 3311/3311, semver-checks против 1.1.0) читал по логам, сам запустил только `cargo dacc rules`. На выпуск оставлены: дата CHANGELOG, маршрут GUIDE и `init` на опубликованной 1.2.0."),
    work: crate::work::w_version_1_2_0,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("38efb3074e6d593f7681746c7f63e9ca89aac019")),
    findings: &[],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
